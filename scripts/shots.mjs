// Screenshots of the settings window for the README, with a throwaway configuration.
// usage: node scripts/shots.mjs target/release/enye-settings.exe docs/images <empty throwaway folder>
import { spawn } from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
const [exe, outDir, cfgDir] = process.argv.slice(2);
const PORT = 9335;
const sleep = ms => new Promise(r => setTimeout(r, ms));
fs.mkdirSync(cfgDir, { recursive: true }); fs.mkdirSync(outDir, { recursive: true });
fs.writeFileSync(path.join(cfgDir, 'config.json'), JSON.stringify({
  sets: ['es', 'pt', 'currency'], custom: { z: ['ž', 'ż'] }, excludedApps: ['game.exe', 'ShooterGame-Win64-Shipping.exe'], gameFolders: ['D:\\Games'],
}));
const child = spawn(exe, [], { env: { ...process.env, ENYE_CONFIG_DIR: cfgDir, WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${PORT}` }, stdio: 'ignore' });
const timer = setTimeout(() => { console.log('timed out'); child.kill(); process.exit(3); }, 50000);
let ws;
for (let i = 0; i < 60 && !ws; i++) {
  try { const t = (await (await fetch(`http://127.0.0.1:${PORT}/json`)).json()).find(t => t.type === 'page'); if (t) ws = new WebSocket(t.webSocketDebuggerUrl); } catch { /* not up yet */ }
  if (!ws) await sleep(200);
}
await new Promise(r => { ws.onopen = r; });
let id = 0; const pending = new Map();
ws.onmessage = e => { const m = JSON.parse(e.data); if (m.id) pending.get(m.id)?.(m); };
const send = (method, params = {}) => new Promise(r => { const i = ++id; pending.set(i, r); ws.send(JSON.stringify({ id: i, method, params })); });
const ev = async expression => (await send('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true })).result.result?.value;
for (let i = 0; i < 40 && !(await ev(`!!document.querySelector('h1')`)); i++) await sleep(150);
await send('Emulation.setDeviceMetricsOverride', { width: 920, height: 640, deviceScaleFactor: 1.5, mobile: false });
await ev(`pollAgent = async () => {}; refresh = async () => {}; state.mica = false; state.agent = { state: 'running', trayIcon: true, listening: true, heldWhy: null, heldProgram: null, triggers: 0, bars: 0, picks: 0, focusLost: 0, fullscreen: 0, otherCopy: null }; state.agentFound = true; state.startupDisabled = false; state.powertoysActive = false; state.powertoysFound = false; state.gamesKnown = 12; state.accent = '#0067c0'; 1`);
const shot = async name => { await sleep(250); const r = await send('Page.captureScreenshot', { format: 'png' }); fs.writeFileSync(path.join(outDir, name + '.png'), Buffer.from(r.result.data, 'base64')); };
for (const lang of ['en', 'es']) {
  await ev(`Object.assign(state.config, { language: '${lang}', theme: 'light' }); render(); 1`);
  for (const page of ['general', 'characters', 'games']) { await ev(`page = '${page}'; render(); document.getElementById('page').scrollTop = 0; 1`); await shot(`settings-${page}.${lang}`); }
  await ev(`state.config.theme = 'dark'; page = 'activation'; render(); 1`);
  await shot(`settings-dark.${lang}`);
}
clearTimeout(timer); child.kill(); await sleep(300); fs.rmSync(cfgDir, { recursive: true, force: true });
console.log(fs.readdirSync(outDir).join(' '));
process.exit(0);
