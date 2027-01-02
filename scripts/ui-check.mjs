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
  const note = () => ev(`document.querySelector('.note')?.textContent || ''`);

  await send('Runtime.enable'); await send('Log.enable'); await send('Page.enable');
  for (let i = 0; i < 40 && !(await ev(`!!document.querySelector('h1')`)); i++) await sleep(150);
  check('window renders', await ev(`!!document.querySelector('h1')`));

  await ev(`change({ language: 'es', theme: 'light' })`); await saved();
  check('spanish texts', (await ev(`[...document.querySelectorAll('.nav-item')][1].textContent`)).includes('Activación'));
  check('page background is solid only without Mica', (await ev(`document.documentElement.classList.contains('solid') === !state.mica`)));
  results.push('INFO  ' + (await ev(`'Mica available: ' + state.mica + '; background painted by the page: ' + getComputedStyle(document.body).backgroundColor + '; ' + navigator.userAgent.replace(/^.*(Windows NT [0-9.]+).*(Edg\\/[0-9.]+).*$/, '$1, $2')`)));
  // Screenshots cannot see Mica, so the rest of the run uses the page's own background, as on Windows 10.
  await ev(`state.mica = false; render(); 1`);
  for (const page of ['general', 'activation', 'characters', 'bar', 'games', 'about']) { await go(page); await shot('light-' + page); }

  // General: the accent button stays readable under the pointer.
  await go('general');
  await ev(`state.agentRunning = false; state.agentFound = true; render(); 1`);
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

  await go('bar');
  await ev(`[...document.querySelectorAll('.switch input')][2].focus(); [...document.querySelectorAll('.switch input')][2].click()`); await saved();
  check('switch saves showDescription', config().showDescription === true);
  check('focus stays on the switch after the redraw', (await focused()) === 'Mostrar el código Unicode', await focused());
  const names = await ev(`[...document.querySelectorAll('.screen button')].map(b => b.getAttribute('aria-label')).join('|')`);
  check('positions have spanish names', names.startsWith('Arriba a la izquierda|Arriba al centro') && names.endsWith('Abajo a la derecha'), names);
  const fromLeft = await ev(`(() => { const i = [...document.querySelectorAll('.switch input')][1]; return i.disabled + ' ' + i.closest('.card').querySelector('.card-desc').textContent; })()`);
  check('"start from the left" is off limits while only Space opens the bar', fromLeft.startsWith('true Solo cuenta'), fromLeft);
  await ev(`document.querySelector('.screen .br').click()`); await saved();
  check('position picker saves and says it', config().position === 'bottom-right' && (await ev(`document.querySelector('.card .value-label').textContent`)) === 'Abajo a la derecha', config().position);

  await go('activation');
  await ev(`(() => { const r = document.querySelector('input[type=range]'); r.value = 420; r.dispatchEvent(new Event('input', {bubbles:true})); r.dispatchEvent(new Event('change', {bubbles:true})); })()`); await saved();
  check('slider saves the delay and names its value', config().inputDelayMs === 420 && (await ev(`document.querySelector('input[type=range]').getAttribute('aria-valuetext')`)) === '420 ms', String(config().inputDelayMs));
  await ev(`(() => { const s = document.querySelector('select'); s.value = 'hold'; s.dispatchEvent(new Event('change', {bubbles:true})); })()`); await saved();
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
  await ev(`(() => { const s = document.querySelector('.add select'); s.value = 'z'; s.dispatchEvent(new Event('change', {bubbles:true})); })()`);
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
  check('excluded app is added; focus stays in the box', config().excludedApps.includes('Test.exe') && (await focused()) === 'add-excludedApps', await focused());
  await type('[data-fid="add-excludedApps"]', 'test.exe'); await sleep(100);
  check('a repeated app is explained', (await note()) === 'Ya está en la lista.', await note());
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
  await ev(`[...document.querySelectorAll('.switch input')][0].click()`); await saved();
  const off = await ev(`[document.querySelectorAll('.card.sub.disabled').length, document.querySelectorAll('.card.sub input:disabled').length, document.querySelectorAll('.card.block.disabled :is(input, button):disabled').length].join()`);
  check('game mode off really disables its options', config().gameMode === false && off === '3,3,2', off);
  await shot('light-games-off');
  await ev(`[...document.querySelectorAll('.switch input')][0].click()`); await saved();

  // A save that fails is explained in the page and clears when saving works again.
  fs.chmodSync(path.join(dir, 'config.json'), 0o444);
  await ev(`change({ detectFullscreen: false })`); await sleep(600);
  const alertText = await ev(`document.querySelector('.banner.error[role=alert] .banner-text')?.textContent || ''`);
  check('a failed save shows an error in the page', alertText.startsWith('No se pudo guardar la configuración'), alertText);
  await shot('light-games-error');
  fs.chmodSync(path.join(dir, 'config.json'), 0o666);
  await ev(`change({ detectFullscreen: true })`); await sleep(600);
  check('the error clears once saving works', (await ev(`!document.querySelector('.banner.error')`)) && config().detectFullscreen === true);

  await go('about');
  const canImport = await ev(`!!document.querySelector('[data-fid="import"]')`);
  if (canImport) {
    await ev(`document.querySelector('[data-fid="import"]').click()`); await sleep(150);
    const asked = await ev(`document.querySelector('[data-fid="import"]').textContent + ' | ' + document.querySelector('[data-fid="import"]').closest('.card').querySelector('.card-desc').textContent`);
    check('import asks before replacing', asked.startsWith('Reemplazar | Se reemplazarán') && config().sets.join() === 'fr,es', asked);
    await shot('light-about-confirm');
    await ev(`document.querySelector('[data-fid="import"]').click()`); await sleep(700);
    const c = config();
    check('import from PowerToys', c.sets.length > 0 && JSON.stringify(c.custom) === '{"z":["ż"]}' && (await ev(`!!document.querySelector('[data-fid="undo"]')`)),
      `${c.trigger}, ${c.position}, ${c.sets.length} sets, ${c.excludedApps.length} excluded, custom kept ${JSON.stringify(c.custom)}`);
    await shot('light-about-imported');
    await ev(`document.querySelector('[data-fid="undo"]').click()`); await saved();
    check('an import can be undone', config().sets.join() === 'fr,es' && config().excludedApps.length === 0 && (await focused()) === 'import', config().sets.join());
    await ev(`document.querySelector('[data-fid="import"]').click()`); await sleep(150);
    await ev(`document.querySelector('[data-fid="import"]').click()`); await sleep(700);
    await go('games'); await ev(`document.getElementById('page').scrollTop = 500`); await shot('light-games-imported');
  } else results.push('SKIP  import from PowerToys: no Quick Accent settings on this computer');

  await ev(`change({ theme: 'dark' })`); await saved();
  for (const page of ['general', 'activation', 'characters', 'bar', 'games']) { await go(page); await shot('dark-' + page); }
  await ev(`change({ language: 'en' })`); await saved();
  await go('activation');
  check('english texts', (await ev(`document.querySelector('h1').textContent`)) === 'Activation');
  await shot('dark-activation-en');
  await send('Emulation.setEmulatedMedia', { features: [{ name: 'forced-colors', value: 'active' }] });
  for (const page of ['general', 'bar']) { await go(page); await shot('contrast-' + page); }
  await send('Emulation.setEmulatedMedia', { features: [] });
  await send('Emulation.setDeviceMetricsOverride', { width: 720, height: 560, deviceScaleFactor: 1, mobile: false });
  for (const page of ['characters', 'games', 'bar']) { await go(page); await sleep(150); await shot('dark-narrow-' + page); }
  const overflow = await ev(`document.documentElement.scrollWidth > window.innerWidth || document.getElementById('page').scrollWidth > document.getElementById('page').clientWidth`);
  check('no horizontal overflow at 720 px', !overflow);
  const navNames = await ev(`[...document.querySelectorAll('.nav-item')].map(b => b.title).join('|')`);
  check('narrow navigation keeps its names as tooltips', navNames.startsWith('General|Activation|Characters|Bar|Games and apps'), navNames);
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
