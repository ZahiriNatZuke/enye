// Drives the settings window through the WebView2 debugging port: functional checks and screenshots to look at.
// usage: node scripts/ui-check.mjs target/release/enye-settings.exe <folder for the screenshots>
// Exit code: 0 all checks pass, 1 a check fails, 3 timed out, 4 the window runs but cannot be driven here.
// It works on a throwaway settings folder. Where PowerToys Quick Accent settings exist it also imports them
// (into that throwaway folder) and undoes the import.
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import net from 'node:net';
import os from 'node:os';
import path from 'node:path';

const [exe, outDir] = process.argv.slice(2);
// From an elevated process WebView2 takes no browser arguments from the environment (nor from HKCU), so the
// debugging port has to come from the machine policy instead, and the caller says which port it wrote there:
//   HKLM\SOFTWARE\Policies\Microsoft\Edge\WebView2\AdditionalBrowserArguments, value "enye-settings.exe"
//   = --remote-debugging-port=<port>, and ENYE_UI_CHECK_PORT=<port>
// Otherwise a port that is free right now: a fixed one can be taken or reserved by the system.
const PORT = Number(process.env.ENYE_UI_CHECK_PORT) || await new Promise((resolve, reject) => {
  const probe = net.createServer().once('error', reject).listen(0, '127.0.0.1', () => {
    const { port } = probe.address();
    probe.close(() => resolve(port));
  });
});
const sleep = ms => new Promise(r => setTimeout(r, ms));
const dir = fs.mkdtempSync(path.join(os.tmpdir(), 'enye-ui-'));
fs.mkdirSync(outDir, { recursive: true });
const child = spawn(exe, [], {
  env: { ...process.env, ENYE_CONFIG_DIR: dir, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` },
  stdio: ['ignore', 'ignore', 'pipe'],
});
let said = '';
let ended = 'still running';
child.stderr.on('data', chunk => { said = (said + chunk).slice(-600); });
child.on('exit', (code, signal) => { ended = `exited with code ${code}${signal ? ', signal ' + signal : ''}`; });
const results = [];
const check = (name, ok, detail = '') => results.push(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? ': ' + detail : ''}`);
const timer = setTimeout(() => { console.log(results.join('\n')); console.log('FAIL  timed out'); child.kill(); process.exit(3); }, 150000);

try {
  let ws;
  let last = 'nothing tried';
  for (let i = 0; i < 150 && !ws; i++) {
    try {
      const targets = await (await fetch(`http://127.0.0.1:${PORT}/json`)).json();
      const target = targets.find(t => t.type === 'page');
      if (target) ws = new WebSocket(target.webSocketDebuggerUrl);
      else last = `the port answers but lists no page: ${JSON.stringify(targets.map(t => [t.type, t.url])).slice(0, 300)}`;
    } catch (error) { last = `no answer on port ${PORT}: ${error.cause?.code || error.message}`; }
    if (!ws) await sleep(200);
  }
  if (!ws && ended === 'still running' && last.startsWith('no answer')) {
    // The window opens, but the browser was started without the debugging flag, so there is nothing to connect
    // to. That is what a recent WebView2 does when this runs elevated: see the note on ENYE_UI_CHECK_PORT above.
    console.log(`SKIP  the settings window is running but WebView2 did not open the debugging port (${last}); if this runs elevated, the port has to be given through the machine policy`);
    clearTimeout(timer);
    child.kill();
    process.exit(4);
  }
  if (!ws) throw new Error(`the settings window could not be driven after 30 s (${last}); the program is ${ended}${said ? '; it said: ' + said.trim() : ''}`);
  await new Promise((resolve, reject) => { ws.onopen = resolve; ws.onerror = reject; });
  let id = 0;
  const pending = new Map();
  const errors = [];
  ws.onmessage = e => {
    const m = JSON.parse(e.data);
    if (m.id) pending.get(m.id)?.(m);
    else if (m.method === 'Runtime.exceptionThrown') errors.push(m.params.exceptionDetails.exception?.description || m.params.exceptionDetails.text);
    else if (m.method === 'Log.entryAdded' && m.params.entry.level === 'error') errors.push(m.params.entry.text);
  };
  const send = (method, params = {}) => new Promise(r => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
  const ev = async expression => {
    const r = await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
    if (r.result.exceptionDetails) throw new Error(r.result.exceptionDetails.exception?.description || 'evaluate failed');
    return r.result.result.value;
  };
  const shot = async name => {
    const r = await send('Page.captureScreenshot', { format: 'png' });
    fs.writeFileSync(path.join(outDir, name + '.png'), Buffer.from(r.result.data, 'base64'));
  };
  const config = () => JSON.parse(fs.readFileSync(path.join(dir, 'config.json'), 'utf8'));
  const go = async page => { await ev(`[...document.querySelectorAll('.nav-item')][${['general', 'activation', 'characters', 'bar', 'games', 'about'].indexOf(page)}].click()`); await sleep(120); };
  const saved = () => sleep(450);
  const type = (selector, text) => ev(`(() => { const i = document.querySelector('${selector}'); i.focus(); i.value = ${JSON.stringify(text)}; i.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true })); })()`);
  const focused = () => ev(`(() => { const a = document.activeElement; return a.dataset.fid || a.getAttribute('aria-label') || a.textContent || a.tagName; })()`);
  // The words of the remark, without the icon in front of them.
  const note = () => ev(`(document.querySelector('.note > span:not(.icon)') || document.querySelector('.note'))?.textContent || ''`);
  const click = fid => ev(`(() => { const c = document.querySelector('[data-fid="${fid}"]'); c.focus(); c.click(); })()`);
  const key = (name, extra = '') => ev(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: '${name}', bubbles: true, cancelable: true${extra} }))`);
  /** Picks a choice of a drop-down list with the mouse, by its visible text. */
  const choose = async (fid, text) => {
    await click(fid); await sleep(80);
    await ev(`[...document.querySelectorAll('.listbox .option')].find(o => o.textContent === ${JSON.stringify(text)}).click()`);
  };
  const agentExe = path.join(path.dirname(exe), 'enye.exe');
  const agent = (...args) => new Promise(resolve => {
    const run = spawn(agentExe, args, { env: { ...process.env, ENYE_CONFIG_DIR: dir }, stdio: ['ignore', 'pipe', 'ignore'] });
    let out = '';
    run.stdout.on('data', chunk => { out += chunk; });
    run.on('error', () => resolve({ code: -1, out: '' }));
    run.on('exit', code => resolve({ code, out }));
  });

  await send('Runtime.enable'); await send('Log.enable'); await send('Page.enable');
  for (let i = 0; i < 40 && !(await ev(`!!document.querySelector('h1')`)); i++) await sleep(150);
  check('window renders', await ev(`!!document.querySelector('h1')`));

  // The page asks the running copy for its state once a second. The checks below draw the states themselves,
  // so that they do not depend on whether an Enye is running on this computer; the real one is tried further down.
  await ev(`window.realPoll = pollAgent; pollAgent = async () => {}; state.agent = { ...state.agent, state: 'stopped', otherCopy: null, heldWhy: null, heldProgram: null }; 1`);
  await ev(`change({ language: 'es', theme: 'light' })`); await saved();
  check('spanish texts', (await ev(`[...document.querySelectorAll('.nav-item')][1].textContent`)).includes('Activación'));
  check('page background is solid only without Mica', (await ev(`document.documentElement.classList.contains('solid') === !state.mica`)));
  results.push('INFO  ' + (await ev(`'Mica available: ' + state.mica + '; background painted by the page: ' + getComputedStyle(document.body).backgroundColor + '; ' + navigator.userAgent.replace(/^.*(Windows NT [0-9.]+).*(Edg\\/[0-9.]+).*$/, '$1, $2')`)));
  // Screenshots cannot see Mica, so the rest of the run uses the page's own background, as on Windows 10.
  await ev(`state.mica = false; render(); 1`);
  for (const page of ['general', 'activation', 'characters', 'bar', 'games', 'about']) { await go(page); await shot('light-' + page); }

  // General: the accent button stays readable under the pointer.
  await go('general');
  await ev(`state.agentFound = true; render(); 1`);
  const box = await ev(`(() => { const r = document.querySelector('.button.accent').getBoundingClientRect(); return [r.x + r.width / 2, r.y + r.height / 2]; })()`);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: box[0], y: box[1] }); await sleep(150);
  const hover = await ev(`(() => { const b = document.querySelector('.button.accent'); const s = getComputedStyle(b); return b.matches(':hover') + ' ' + s.backgroundColor + ' / ' + s.color; })()`);
  await shot('light-general-hover');
  check('accent button keeps its fill on hover', hover.startsWith('true') && !/rgba\(0, 0, 0, 0\.04\)/.test(hover), hover);
  await send('Input.dispatchMouseEvent', { type: 'mouseMoved', x: 5, y: 400 });
  const onAccent = async accent => { await ev(`state.accent = '${accent}'; render(); 1`); return ev(`getComputedStyle(document.documentElement).getPropertyValue('--on-accent').trim()`); };
  const drawn = [await onAccent('#0078d7'), await onAccent('#e81123'), await onAccent('#ffb900')].join();
  check('text on the accent is white on the Windows blues and reds, black on a bright yellow', drawn === '#fff,#fff,#000', drawn);
  await ev(`state.accent = '#0067c0'; render(); 1`);

  // The drop-down list is the page's own: the system's opens outside the window and cannot follow its look.
  check('no drop-down of the system is left', (await ev(`document.querySelectorAll('select').length`)) === 0);
  await click('sel-theme'); await sleep(80);
  const list = await ev(`(() => { const b = document.querySelector('[data-fid="sel-theme"]'); const l = document.querySelector('.listbox'); const o = [...l.children];
    const r = l.getBoundingClientRect(); const br = b.getBoundingClientRect();
    return [b.getAttribute('role'), b.getAttribute('aria-expanded'), b.getAttribute('aria-controls') === l.id, l.getAttribute('role'), o.map(x => x.getAttribute('role') + ':' + x.getAttribute('aria-selected')).join(),
      b.getAttribute('aria-activedescendant') === o[1].id, r.top >= br.bottom && r.bottom <= innerHeight && r.right <= innerWidth].join(' '); })()`);
  check('the list opens under its button, inside the window, and says what it is', list === 'combobox true true listbox option:false,option:true,option:false true true', list);
  await shot('light-general-list');
  await key('ArrowDown'); await key('Enter'); await saved();
  check('arrows and Enter choose; the focus stays on the list button', config().theme === 'dark' && (await focused()) === 'sel-theme' && !(await ev(`!!document.querySelector('.listbox')`)), config().theme + ' / ' + await focused());
  await key('Enter'); await key('Home'); await key('Escape'); await saved();
  check('Esc closes the list without choosing', config().theme === 'dark' && !(await ev(`!!document.querySelector('.listbox')`)) && (await focused()) === 'sel-theme', config().theme);
  await key('c'); await sleep(50);
  const typed = await ev(`document.querySelector('.option.active')?.textContent || ''`);
  await key('Tab'); await saved();
  check('typing a letter jumps to the choice that starts with it, and Tab closes the list without taking it', typed === 'Claro' && config().theme === 'dark' && !(await ev(`!!document.querySelector('.listbox')`)), typed + ' / ' + config().theme);
  await click('sel-theme'); await sleep(50); await key('c'); await key('Enter'); await saved();
  check('Enter takes the choice that was typed', config().theme === 'light', config().theme);

  // What people asked for and already existed is on the first page.
  await click('tg-holdOnly'); await saved();
  check('"just hold the letter" is one switch away on the first page', config().trigger === 'hold' && (await focused()) === 'tg-holdOnly', config().trigger);
  await click('tg-holdOnly'); await saved();
  check('turning it off goes back to the key there was', config().trigger === 'space', config().trigger);
  await click('tg-sortByUsage'); await saved();
  check('"sort by usage" is on the first page too', config().sortByUsage === false);
  await click('tg-sortByUsage'); await saved();
  const holdEntry = await ev(`document.querySelector('[data-fid="tg-holdOnly"]').closest('.card').querySelector('.card-desc').textContent`);
  check('the entry for "just hold the letter" says the activation key in use', holdEntry.includes('(ahora: Espacio)'), holdEntry);
  await click('go-activation'); await sleep(120);
  const wentTo = await ev(`document.querySelector('h1').textContent`);
  await go('general'); await click('go-bar'); await sleep(120);
  check('both entries lead to the page where the setting lives', wentTo === 'Activación' && (await ev(`document.querySelector('h1').textContent`)) === 'Barra', wentTo);
  await go('general');

  // The state of Enye is said on the page, with what to do about it.
  await ev(`state.agent = { ...state.agent, state: 'paused', trayIcon: true }; render(); 1`);
  const paused = await ev(`document.querySelector('.brand-state').textContent + ' | ' + document.querySelector('.banner .banner-text').textContent + ' | ' + (document.querySelector('[data-fid="resume"]')?.textContent || '')`);
  check('a pause is shown with the way out of it', paused.startsWith('En pausa | Enye está en pausa') && paused.endsWith('| Reanudar'), paused);
  await shot('light-general-paused');
  await ev(`state.agent = { ...state.agent, state: 'running', heldWhy: 'windows-game', heldProgram: 'blender.exe' }; render(); 1`);
  const held = await ev(`document.querySelector('.group.status .card-desc').textContent`);
  check('the page says where Enye last held back and why', held.includes('blender.exe') && held.includes('Windows lo tiene apuntado como juego'), held);
  await shot('light-general-held');
  await click('not-game'); await saved();
  check('"not a game" stops treating that program as one', config().allowedApps.join() === 'blender.exe' && !(await ev(`!!document.querySelector('[data-fid="not-game"]')`)), config().allowedApps.join());
  await click('undo'); await saved();
  check('and it can be undone from the same page', config().allowedApps.length === 0, config().allowedApps.join());
  await click('tg-trayIcon'); await saved();
  const noIcon = await ev(`document.querySelector('[data-fid="tg-trayIcon"]').closest('.card').querySelector('.card-desc').textContent + ' | ' + (document.querySelector('[data-fid="quit-agent"]')?.textContent || '')`);
  check('without the icon the page says how to come back and offers to exit', config().trayIcon === false && noIcon.startsWith('Enye sigue funcionando sin icono') && noIcon.endsWith('| Cerrar Enye'), noIcon);
  await shot('light-general-no-icon');
  await click('tg-trayIcon'); await saved();
  await click('tg-enabled'); await click('tg-enabled'); await saved();
  await ev(`state.powertoysActive = !state.powertoysActive; render(); 1`);
  check('a notice that appears does not move the focus to another control', (await focused()) === 'tg-enabled', await focused());
  await ev(`state.powertoysActive = !state.powertoysActive; state.agent = { ...state.agent, state: 'stopped', heldWhy: null, heldProgram: null }; render(); 1`);

  await go('bar');
  await click('tg-showDescription'); await saved();
  check('switch saves showDescription', config().showDescription === true);
  check('focus stays on the switch after the redraw', (await focused()) === 'tg-showDescription', await focused());
  const names = await ev(`[...document.querySelectorAll('.screen button')].map(b => b.getAttribute('aria-label')).join('|')`);
  check('positions have spanish names', names.startsWith('Arriba a la izquierda|Arriba al centro') && names.endsWith('Abajo a la derecha'), names);
  const fromLeft = await ev(`(() => { const i = document.querySelector('[data-fid="tg-startFromLeft"]'); return i.disabled + ' ' + i.closest('.card').querySelector('.card-desc').textContent; })()`);
  check('"start from the left" is off limits while only Space opens the bar', fromLeft.startsWith('true Solo cuenta'), fromLeft);
  await ev(`document.querySelector('.screen .br').click()`); await saved();
  check('position picker saves and says it', config().position === 'bottom-right' && (await ev(`document.querySelector('.screen').previousElementSibling.textContent`)) === 'Abajo a la derecha', config().position);
  const sizeShown = await ev(`document.querySelector('[data-fid="sel-bar-size"]').textContent.trim()`);
  await ev(`change({ barSize: 'small' })`); await saved();
  const sizeNow = await ev(`document.querySelector('[data-fid="sel-bar-size"]').textContent.trim()`);
  check('the bar has three sizes; the middle one is the default and a change is saved', sizeShown === 'Mediana' && config().barSize === 'small' && sizeNow === 'Pequeña', `${sizeShown} -> ${sizeNow}, saved ${config().barSize}`);
  await click('tg-atCaret'); await saved();
  const fallback = await ev(`document.querySelector('.screen').closest('.card').querySelector('.card-desc').textContent`);
  check('the bar can follow the text cursor, and the fixed position becomes the fallback', config().atCaret === true && fallback.startsWith('Dónde aparece cuando el programa no dice'), fallback);
  await shot('light-bar-caret');
  await click('tg-atCaret'); await saved();

  await go('activation');
  await ev(`(() => { const r = document.querySelector('input[type=range]'); r.value = 420; r.dispatchEvent(new Event('input', {bubbles:true})); r.dispatchEvent(new Event('change', {bubbles:true})); })()`); await saved();
  check('slider saves the delay and names its value', config().inputDelayMs === 420 && (await ev(`document.querySelector('input[type=range]').getAttribute('aria-valuetext')`)) === '420 ms', String(config().inputDelayMs));
  await choose('sel-trigger', 'Solo mantener la letra'); await saved();
  check('trigger select saves and shows hold time', config().trigger === 'hold' && (await ev(`document.querySelector('.group').textContent`)).includes('Tiempo de pulsación'));
  await ev(`change({ trigger: 'arrows' })`); await saved();
  const step3 = await ev(`document.querySelectorAll('.steps li')[2].textContent`);
  check('how-to does not promise Space in arrows mode', !step3.includes('Espacio') && step3.includes('←'), step3);
  await shot('light-activation-arrows');
  await ev(`change({ trigger: 'space' })`); await saved();

  await go('characters');
  await ev(`document.querySelector('[data-fid="set-fr"]').focus(); document.querySelector('[data-fid="set-fr"]').click()`); await saved();
  check('enabling a set saves it and keeps the focus on it', config().sets.join() === 'es,fr' && (await focused()) === 'set-fr', config().sets.join() + ' / ' + await focused());
  await ev(`document.querySelector('[data-fid="up-fr"]').focus(); document.querySelector('[data-fid="up-fr"]').click()`); await saved();
  check('a set can be moved up; focus goes to its enabled neighbour', config().sets.join() === 'fr,es' && (await focused()) === 'down-fr', config().sets.join() + ' / ' + await focused());
  await shot('light-characters-order');
  await choose('sel-key', 'Z');
  check('the key list shows the key that was chosen', (await ev(`document.querySelector('[data-fid="sel-key"]').textContent`)) === 'Z');
  await click('sel-key'); await sleep(120);
  const opened = await ev(`!!document.querySelector('.listbox')`);
  await ev(`document.getElementById('page').scrollTop -= 60`); await sleep(120);
  check('the list opens on a button that had to be scrolled into view, and goes away when the page moves', opened && !(await ev(`!!document.querySelector('.listbox')`)), String(opened));
  await type('[data-fid="add-custom"]', 'ž ż'); await saved();
  check('custom characters save; focus stays in the box, emptied', JSON.stringify(config().custom) === '{"z":["ž","ż"]}' && (await focused()) === 'add-custom' && (await ev(`document.activeElement.value`)) === '', JSON.stringify(config().custom) + ' / ' + await focused());
  await type('[data-fid="add-custom"]', 'ž'); await sleep(100);
  check('a repeated custom character is explained', (await note()) === 'Ya está en la lista.' && (await ev(`document.activeElement.value`)) === 'ž', await note());
  await type('[data-fid="add-custom"]', 'abcdefghi'); await sleep(100);
  check('an over-long custom item is explained, not dropped in silence', (await note()).startsWith('Cada elemento admite hasta 8') && JSON.stringify(config().custom) === '{"z":["ž","ż"]}', await note());
  await shot('light-characters-custom');
  await ev(`document.querySelector('.chip button').click()`); await saved();
  check('custom character can be removed', JSON.stringify(config().custom) === '{"z":["ż"]}', JSON.stringify(config().custom));

  await go('games');
  await type('[data-fid="add-excludedApps"]', 'Test.exe'); await saved();
  check('excluded app is added; focus stays in the box, emptied', config().excludedApps.includes('Test.exe') && (await focused()) === 'add-excludedApps' && (await ev(`document.activeElement.value`)) === '', await focused());
  await type('[data-fid="add-excludedApps"]', 'test.exe'); await sleep(100);
  check('a repeated app is explained', (await note()) === 'Ya está en la lista.', await note());
  await type('[data-fid="add-gameFolders"]', 'C:\\'); await sleep(100);
  check('a whole drive is refused as a game folder, and said', (await note()).startsWith('Escribe la ruta completa de una carpeta') && config().gameFolders.length === 0, await note());
  await type('[data-fid="add-gameFolders"]', '"Z:\\enye-no-such-folder"'); await sleep(500);
  check('a quoted path is kept without its quotes, and a folder that is not there is pointed out', config().gameFolders.join() === 'Z:\\enye-no-such-folder' && (await note()).startsWith('Añadida. Esa carpeta no existe'), config().gameFolders.join() + ' / ' + await note());
  await ev(`document.querySelector('[data-fid^="rm-gameFolders-"]').click()`); await saved();
  await ev(`(() => { const i = document.querySelector('[data-fid="add-excludedApps"]'); i.focus(); i.value = 'medio escr'; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await go('bar'); await go('games');
  check('half-typed text survives a visit to another page', (await ev(`document.querySelector('[data-fid="add-excludedApps"]').value`)) === 'medio escr');
  await ev(`(() => { const i = document.querySelector('[data-fid="add-excludedApps"]'); i.value = ''; i.dispatchEvent(new Event('input', { bubbles: true })); })()`);
  await ev(`document.querySelector('[data-fid="picker"]').click()`); await sleep(500);
  const picked = await ev(`document.querySelectorAll('.picker button').length`);
  check('open apps picker lists applications and takes the focus', picked > 0 && (await focused()) === 'pick-0', picked + ' apps, focus ' + await focused());
  await shot('light-games-picker');
  await ev(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`); await sleep(150);
  check('Esc closes the picker and returns to its button', (await ev(`!document.querySelector('.picker')`)) && (await focused()) === 'picker', await focused());
  await ev(`document.querySelector('.row .icon-button[aria-label="Quitar Test.exe"]').click()`); await saved();
  check('excluded app is removed', config().excludedApps.length === 0);
  const offered = await ev(`document.querySelector('[data-fid="undo"]')?.parentElement.textContent || ''`);
  await ev(`document.querySelector('[data-fid="undo"]').click()`); await saved();
  check('a removal can be undone', offered.startsWith('Se quitó «Test.exe».') && config().excludedApps.join() === 'Test.exe' && (await focused()) === 'add-excludedApps', offered + ' / ' + config().excludedApps.join());
  await ev(`document.querySelector('.row .icon-button[aria-label="Quitar Test.exe"]').click()`); await saved();
  await click('tg-gameMode'); await saved();
  const off = await ev(`[document.querySelectorAll('.card.sub.disabled').length, document.querySelectorAll('.card.sub input:disabled').length, document.querySelectorAll('.card.block.disabled :is(input, button):disabled').length].join()`);
  check('game mode off really disables its options', config().gameMode === false && off === '3,3,4', off);
  await shot('light-games-off');
  await click('tg-gameMode'); await saved();

  // A save that fails is explained in the page and clears when saving works again.
  fs.chmodSync(path.join(dir, 'config.json'), 0o444);
  await ev(`change({ detectFullscreen: false })`); await sleep(600);
  const alertText = await ev(`document.querySelector('.banner.error[role=alert] .banner-text')?.textContent || ''`);
  check('a failed save shows an error in the page', alertText.startsWith('No se pudo guardar la configuración'), alertText);
  await shot('light-games-error');
  fs.chmodSync(path.join(dir, 'config.json'), 0o666);
  await ev(`change({ detectFullscreen: true })`); await sleep(600);
  check('the error clears once saving works', (await ev(`!document.querySelector('.banner.error')`)) && config().detectFullscreen === true);

  // Another program wrote the settings while the window was open: the window takes them, it does not write over them.
  const outside = { ...config(), inputDelayMs: 610 };
  await sleep(30);
  fs.writeFileSync(path.join(dir, 'config.json'), JSON.stringify(outside));
  await ev(`change({ showDescription: false })`); await sleep(700);
  const taken = await ev(`state.config.inputDelayMs + ' ' + (document.querySelector('.banner.error .banner-text')?.textContent || '')`);
  check('a change made outside the window is read, not overwritten', config().inputDelayMs === 610 && taken.startsWith('610 La configuración cambió desde fuera'), taken);
  await click('close-error');
  // Reading again brought back what this computer has; the screenshots go on with the page's own background.
  await ev(`state.mica = false; render(); 1`);

  await go('about');
  const canImport = await ev(`!!document.querySelector('[data-fid="import"]')`);
  if (canImport) {
    await click('import'); await sleep(150);
    const asked = await ev(`document.querySelector('[data-fid="import-replace"]').textContent + ' | ' + document.querySelector('[data-fid="import-replace"]').closest('.card').querySelector('.card-desc').textContent`);
    check('import asks before replacing, with the focus on the way back', asked.startsWith('Reemplazar | Se reemplazarán') && config().sets.join() === 'fr,es' && (await focused()) === 'import-cancel', asked + ' / ' + await focused());
    await shot('light-about-confirm');
    await click('import-replace'); await sleep(700);
    const c = config();
    check('import from PowerToys', c.sets.length > 0 && JSON.stringify(c.custom) === '{"z":["ż"]}' && (await ev(`!!document.querySelector('[data-fid="undo"]')`)),
      `${c.trigger}, ${c.position}, ${c.sets.length} sets, ${c.excludedApps.length} excluded, custom kept ${JSON.stringify(c.custom)}`);
    await shot('light-about-imported');
    await ev(`document.querySelector('[data-fid="undo"]').click()`); await saved();
    check('an import can be undone', config().sets.join() === 'fr,es' && config().excludedApps.length === 0 && (await focused()) === 'import', config().sets.join());
    await click('import'); await sleep(150);
    await click('import-replace'); await sleep(700);
    await click('import'); await sleep(150);
    await click('import-replace'); await sleep(700);
    await go('characters');
    const stillThere = await ev(`document.querySelector('[data-fid="undo"]')?.textContent || ''`);
    await click('undo'); await saved();
    check('importing twice and looking at another page still undoes to what there was before', stillThere === 'Deshacer' && config().sets.join() === 'fr,es', stillThere + ' / ' + config().sets.join());
    await go('about');
    await click('import'); await sleep(150);
    await click('import-replace'); await sleep(700);
    await go('games'); await ev(`document.getElementById('page').scrollTop = 500`); await shot('light-games-imported');
  } else results.push('SKIP  import from PowerToys: no Quick Accent settings on this computer');

  await ev(`change({ theme: 'dark' })`); await saved();
  for (const page of ['general', 'activation', 'characters', 'bar', 'games']) { await go(page); await shot('dark-' + page); }
  await go('general'); await click('sel-language'); await sleep(120); await shot('dark-general-list'); await key('Escape');
  await ev(`change({ language: 'en' })`); await saved();
  await go('activation');
  check('english texts', (await ev(`document.querySelector('h1').textContent`)) === 'Activation');
  await shot('dark-activation-en');
  await send('Emulation.setEmulatedMedia', { features: [{ name: 'forced-colors', value: 'active' }] });
  for (const page of ['general', 'bar']) { await go(page); await shot('contrast-' + page); }
  await go('general'); await click('sel-language'); await sleep(120); await key('ArrowDown');
  const marked = await ev(`(() => { const o = [...document.querySelectorAll('.listbox .option')]; const a = getComputedStyle(o.find(x => x.classList.contains('active'))).backgroundColor; return a !== getComputedStyle(o.find(x => !x.classList.contains('active') && x.getAttribute('aria-selected') !== 'true')).backgroundColor; })()`);
  const readable = await ev(`(() => { const o = document.querySelector('.listbox .option.active'); const c = getComputedStyle(o); const lum = v => { const [r, g, b] = v.match(/[0-9.]+/g).slice(0, 3).map(Number).map(x => (x / 255 <= 0.03928 ? x / 255 / 12.92 : ((x / 255 + 0.055) / 1.055) ** 2.4)); return 0.2126 * r + 0.7152 * g + 0.0722 * b; };
    const [a, b] = [lum(c.backgroundColor), lum(c.color)].sort((x, y) => y - x); return Math.round((a + 0.05) / (b + 0.05) * 10) / 10; })()`);
  check('in a contrast theme the highlighted choice of a list is told apart and its text can be read', marked && readable >= 7, `contrast ${readable}:1`);
  await shot('contrast-general-list'); await key('Escape');
  await send('Emulation.setEmulatedMedia', { features: [] });
  await send('Emulation.setDeviceMetricsOverride', { width: 720, height: 560, deviceScaleFactor: 1, mobile: false });
  for (const page of ['characters', 'games', 'bar']) { await go(page); await sleep(150); await shot('dark-narrow-' + page); }
  const overflow = await ev(`document.documentElement.scrollWidth > window.innerWidth || document.getElementById('page').scrollWidth > document.getElementById('page').clientWidth`);
  check('no horizontal overflow at 720 px', !overflow);
  const navNames = await ev(`[...document.querySelectorAll('.nav-item')].map(b => b.title).join('|')`);
  check('narrow navigation keeps its names as tooltips', navNames.startsWith('General|Activation|Characters|Bar|Games and apps'), navNames);
  await send('Emulation.clearDeviceMetricsOverride');

  // With a real Enye: what its icon does is seen in the window, and what the window does reaches it. Only
  // where none is running (two would answer the same keys), on the throwaway settings, and closed at the end.
  const before = fs.existsSync(agentExe) ? await agent('--state') : { code: 0 };
  if (!fs.existsSync(agentExe)) results.push('SKIP  the window with a running Enye: enye.exe is not next to the window');
  else if (before.code !== 1) results.push('SKIP  the window with a running Enye: one is already running on this computer');
  else {
    const resident = spawn(agentExe, [], { env: { ...process.env, ENYE_CONFIG_DIR: dir }, stdio: 'ignore' });
    try {
      for (let i = 0; i < 30 && (await agent('--state')).code !== 0; i++) await sleep(100);
      await ev(`change({ language: 'es', trayIcon: true })`); await saved();
      await ev(`pollAgent = window.realPoll; 1`);
      await go('general');
      const state = () => ev(`document.querySelector('.brand-state').textContent`);
      const within = async (wanted, ms) => { for (let waited = 0; waited <= ms; waited += 100) { if ((await state()) === wanted) return waited; await sleep(100); } return -1; };
      const seen = await within('En ejecución', 2500);
      check('the window sees the Enye that is running', seen >= 0, await state());
      await agent('--pause');
      const shown = await within('En pausa', 2000);
      check('a pause made outside the window shows in it within two seconds', shown >= 0 && (await ev(`!!document.querySelector('[data-fid="resume"]')`)), `${shown} ms`);
      await click('resume');
      const back = await within('En ejecución', 2500);
      check('"Resume" in the window resumes Enye', back >= 0 && (await agent('--state')).out.startsWith('running'), (await agent('--state')).out.split('\n')[0]);
      await click('pause');
      const again = await within('En pausa', 2500);
      check('"Pause" in the window pauses Enye', again >= 0 && (await agent('--state')).out.startsWith('paused'), (await agent('--state')).out.split('\n')[0]);
      await agent('--resume'); await within('En ejecución', 2500);
      await click('tg-trayIcon'); await sleep(900);
      const hidden = (await agent('--state')).out;
      check('turning the icon off takes it away and Enye keeps running', /^running/.test(hidden) && /tray icon\tno/.test(hidden), hidden.split('\n').filter(l => /^running|tray/.test(l)).join(' / '));
      await click('quit-agent');
      const gone = await within('Detenido', 3000);
      check('"Exit Enye" in the window closes it', gone >= 0 && (await agent('--state')).code === 1, await state());
    } finally {
      await agent('--quit');
      resident.kill();
    }
  }
  // Updates: what the page shows and when it refuses, without installing anything.
  await ev(`transient.update = { version: '99.0.0' }; transient.drafts = { 'add-gameFolders': 'half typed' }; render(); 1`);
  check('a newer version is offered over the page', (await ev(`!!document.querySelector('[data-fid="update-now"]') && document.querySelector('#page').textContent.includes('99.0.0')`)));
  await click('update-now'); await sleep(200);
  check('with something half typed it is not installed', (await ev(`transient.update.wait === true && !transient.update.busy`)));
  await ev(`transient.drafts = {}; transient.update = { version: '99.0.0', busy: true }; render(); 1`);
  check('while it installs nothing can be changed', (await ev(`document.getElementById('page').inert && document.getElementById('nav').inert`)));
  await ev(`transient.update = { version: '99.0.0' }; render(); 1`);
  await click('update-later');
  check('and it can be put off', (await ev(`!document.querySelector('[data-fid="update-now"]') && !document.getElementById('page').inert`)));
  check('no script errors', errors.length === 0, errors.join(' | '));
  check('config stayed valid JSON with version 1', config().version === 1);
} catch (error) {
  check('run completed', false, String(error));
}
clearTimeout(timer);
child.kill();
await sleep(300);
try { fs.chmodSync(path.join(dir, 'config.json'), 0o666); } catch { /* already gone */ }
fs.rmSync(dir, { recursive: true, force: true });
console.log(results.join('\n'));
process.exit(results.some(r => r.startsWith('FAIL')) ? 1 : 0);
