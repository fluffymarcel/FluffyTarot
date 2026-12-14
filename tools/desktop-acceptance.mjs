import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { copyFile, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
import { createServer } from 'node:net';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const [binary, captures] = process.argv.slice(2);
assert(process.platform === 'win32' && binary && captures,
  'Usage on Windows: node tools/desktop-acceptance.mjs <portable executable> <screenshot directory>');
const screenshotDir = resolve(captures);
await mkdir(screenshotDir, { recursive: true });
const fixture = await mkdtemp(join(tmpdir(), 'fluffytarrot-desktop-'));
const exe = join(fixture, 'FluffyTarrot.exe');
const locationKey = 'fluffytarrot.yumiko-position.v1';
const companion = '.welcome .companion, .reading-host:not(.hidden) .companion';
let app, socket, evaluate, command;
const pending = new Map();

async function wait(description, probe, timeout = 12000) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    assert(app && app.exitCode === null && app.signalCode === null, 'Desktop app exited before acceptance completed');
    const result = await probe();
    if (result) return result;
    await sleep(100);
  }
  throw new Error(`Timed out waiting for ${description}`);
}

async function launch() {
  const listener = createServer();
  await new Promise((ready, reject) => {
    listener.once('error', reject);
    listener.listen(0, '127.0.0.1', ready);
  });
  const { port } = listener.address();
  await new Promise((done) => listener.close(done));
  app = spawn(exe, [], {
    cwd: fixture,
    stdio: 'ignore',
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: join(fixture, 'webview'),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    },
  });
  await new Promise((ready, reject) => {
    app.once('spawn', ready);
    app.once('error', reject);
  });
  const target = await wait('native Tauri WebView', async () => {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(1000) });
      return (await response.json()).find(({ type, url }) => type === 'page' && url.startsWith('http://tauri.localhost'));
    } catch {
      return undefined;
    }
  }, 45000);
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((ready, reject) => {
    socket.addEventListener('open', ready, { once: true });
    socket.addEventListener('error', () => reject(new Error('Could not attach to the desktop WebView')), { once: true });
  });
  socket.addEventListener('message', ({ data }) => {
    const reply = JSON.parse(data);
    const callback = pending.get(reply.id);
    if (callback) callback(reply);
  });
  let id = 0;
  command = (method, params = {}) => new Promise((done, reject) => {
    const serial = ++id;
    const timeout = setTimeout(() => {
      pending.delete(serial);
      reject(new Error(`WebView command timed out: ${method}`));
    }, 8000);
    pending.set(serial, (reply) => {
      clearTimeout(timeout);
      pending.delete(serial);
      if (reply.error) reject(new Error(reply.error.message));
      else done(reply.result);
    });
    socket.send(JSON.stringify({ id: serial, method, params }));
  });
  evaluate = async (expression) => {
    const { result, exceptionDetails } = await command('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
    return result.value;
  };
  await wait('Archive rendered', () => evaluate('Boolean(document.querySelector(".welcome"))'));
  await command('Emulation.setDeviceMetricsOverride', { width: 1120, height: 780, deviceScaleFactor: 1, mobile: false });
  await command('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
}

async function closeApp() {
  socket?.close();
  socket = undefined;
  assert(app && app.exitCode === null && app.signalCode === null, 'Desktop app exited before the normal shutdown check');
  execFileSync('powershell.exe', ['-NoProfile', '-NonInteractive', '-Command',
    `$p = Get-Process -Id ${app.pid} -ErrorAction Stop; if (!$p.CloseMainWindow()) { exit 1 }`],
  { timeout: 10000 });
  const deadline = Date.now() + 12000;
  while (app.exitCode === null && Date.now() < deadline) await sleep(100);
  assert.equal(app.exitCode, 0, 'Desktop process did not exit normally');
}

async function click(selector) {
  const query = `document.querySelector(${JSON.stringify(selector)})`;
  await wait(selector, () => evaluate(`Boolean(${query} && !${query}.disabled)`));
  await evaluate(`${query}.click()`);
}

async function screenshot(name) {
  const { data } = await command('Page.captureScreenshot', { format: 'png' });
  await writeFile(join(screenshotDir, `${name}.png`), Buffer.from(data, 'base64'));
}

const spriteProbe = `(() => {
  const button = document.querySelector(${JSON.stringify(companion)});
  const sprite = button?.querySelector('.sprite');
  if (!sprite) return null;
  const { left, right, top, bottom, width, height } = sprite.getBoundingClientRect();
  const lane = button.parentElement.getBoundingClientRect();
  const hit = document.elementFromPoint(left + width / 2, top + height / 2);
  const css = getComputedStyle(sprite);
  const visible = width > 0 && height > 0 && css.visibility === 'visible' && css.backgroundImage !== 'none' &&
    left >= Math.max(0, lane.left) - 1 && top >= Math.max(0, lane.top) - 1 &&
    right <= Math.min(innerWidth, lane.right) + 1 && bottom <= Math.min(innerHeight, lane.bottom) + 1 &&
    (hit === button || button.contains(hit));
  return { visible, left, top, width, height, areaLeft: lane.left, areaTop: lane.top,
    travelX: lane.width - width, travelY: lane.height - height, image: css.backgroundImage };
})()`;

async function sprite() {
  const geometry = await wait('visible, unclipped and unobstructed Yumiko', async () => {
    const candidate = await evaluate(spriteProbe);
    return candidate?.visible && candidate;
  });
  const atlasUrl = JSON.parse(geometry.image.slice(4, -1));
  assert(await evaluate(`(async () => {
    const atlas = new Image();
    atlas.src = ${JSON.stringify(atlasUrl)};
    await atlas.decode();
    return atlas.naturalWidth > 0;
  })()`), 'The Yumiko atlas did not load');
  return geometry;
}

function savedPosition() {
  return evaluate(`JSON.parse(localStorage.getItem(${JSON.stringify(locationKey)}) ?? 'null')`);
}

async function dragYumiko() {
  const rect = await sprite();
  assert(rect.travelX > 75 && rect.travelY > 18, 'Yumiko has no room to move');
  const x = rect.left + rect.width / 2;
  const y = rect.top + rect.height / 2;
  const toX = rect.areaLeft + rect.width / 2 + rect.travelX * 0.36;
  const toY = rect.areaTop + rect.height / 2 + rect.travelY * 0.55;
  await command('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
  await command('Input.dispatchMouseEvent', { type: 'mouseMoved', x: toX, y: toY, button: 'left', buttons: 1 });
  await command('Input.dispatchMouseEvent', { type: 'mouseReleased', x: toX, y: toY, button: 'left', buttons: 0, clickCount: 1 });
  const position = await savedPosition();
  assert(position && Math.abs(position[0] - 0.36) < 0.04 && Math.abs(position[1] - 0.55) < 0.06, 'Mouse drag did not persist both axes');
  return position;
}

async function assertPosition(position) {
  let latest;
  try {
    await wait('saved Yumiko position rendered', async () => {
      latest = await evaluate(spriteProbe);
      if (!latest?.visible) return false;
      const dx = latest.left - (latest.areaLeft + latest.travelX * position[0]);
      const dy = latest.top - (latest.areaTop + latest.travelY * position[1]);
      return Math.abs(dx) < 2 && Math.abs(dy) < 2;
    });
  } catch (error) {
    throw new Error(`Saved position was not rendered: ${JSON.stringify({ position, latest })}`, { cause: error });
  }
}

async function select(selector, value) {
  await evaluate(`(() => {
    const select = document.querySelector(${JSON.stringify(selector)});
    select.value = ${JSON.stringify(value)};
    select.dispatchEvent(new Event('change', { bubbles: true }));
  })()`);
}

try {
  await copyFile(resolve(binary), exe);
  await launch();
  await click('nav button:last-child');
  await wait('Appearance settings', () => evaluate('Boolean(document.querySelector(".theme-grid"))'));
  await click('input[name="theme"][value="cyberpunk-2077"]');
  await select('select[aria-describedby="appearance-mode-description"]', 'dark');
  await evaluate(`[...document.querySelectorAll('.settings label')].find(
    (label) => label.innerText === 'Show furry mascot').querySelector('input').click()`);
  await click('nav button:first-child');
  await sprite();
  await screenshot('archive');
  await click('nav button:nth-child(2)');
  await wait('Reading question', () => evaluate('Boolean(document.querySelector("#reading-question"))'));
  await screenshot('reading');
  await sprite();
  for (const style of ['main', 'capri', 'misty', 'unicorn']) {
    await click('nav button:last-child');
    await wait('style selector', () => evaluate('Boolean(document.querySelector(".settings select:has(option[value=unicorn])"))'));
    await select('.settings select:has(option[value=unicorn])', style);
    await click('nav button:nth-child(2)');
    const { image } = await sprite();
    assert(image.includes(`${style === 'main' ? 'spritesheet' : style}-`), `Incorrect atlas for ${style}`);
  }
  await click('.reading-host .reset-position');
  const position = await dragYumiko();
  await click('nav button:first-child');
  await assertPosition(position);
  await command('Emulation.setDeviceMetricsOverride', { width: 800, height: 600, deviceScaleFactor: 1.25, mobile: false });
  await assertPosition(position);
  await click('nav button:nth-child(2)');
  await assertPosition(position);
  await screenshot('reading-resized');
  await closeApp();
  await launch();
  await assertPosition(position);
  await click('nav button:nth-child(2)');
  await assertPosition(position);
  await screenshot('reading-restored');
  await closeApp();
  console.log('Windows desktop acceptance passed: Archive and Reading, all four styles, drag, resize and process restart.');
} finally {
  socket?.close();
  if (app && app.exitCode === null && app.signalCode === null) {
    const stopped = new Promise((done) => app.once('exit', done));
    if (app.kill()) await stopped;
  }
  await rm(fixture, { recursive: true, force: true, maxRetries: 8, retryDelay: 250 });
}
