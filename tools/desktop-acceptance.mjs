import assert from 'node:assert/strict';
import { spawn, execFileSync } from 'node:child_process';
import { constants } from 'node:fs';
import { cp, copyFile, mkdir, mkdtemp, rm, writeFile } from 'node:fs/promises';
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
let webviewProbe = { responses: 0, targets: [], lastError: null };
let processOutput = "";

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
    stdio: ['ignore', 'pipe', 'pipe'],
    env: {
      ...process.env,
      WEBVIEW2_USER_DATA_FOLDER: join(fixture, 'webview'),
      WEBVIEW2_ADDITIONAL_BROWSER_ARGUMENTS: `--remote-debugging-port=${port}`,
    },
  });
  for (const stream of [app.stdout, app.stderr]) stream?.on('data', data => {
    processOutput = (processOutput + data.toString()).slice(-16000);
  });
  await new Promise((ready, reject) => {
    app.once('spawn', ready);
    app.once('error', reject);
  });
  const target = await wait('native Tauri WebView', async () => {
    try {
      const response = await fetch(`http://127.0.0.1:${port}/json/list`, { signal: AbortSignal.timeout(1000) });
      const targets = await response.json();
      webviewProbe.responses++;
      webviewProbe.targets = targets.map(({ type, url }) => ({ type, url }));
      return targets.find(({ type, url }) => type === 'page' && url.startsWith('http://tauri.localhost'));
    } catch (error) {
      webviewProbe.lastError = error.message;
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
    }, method === 'Runtime.evaluate' ? 25000 : 8000);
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
  assert(rect.travelX > 75 && rect.travelY > 14, 'Yumiko has no room to move');
  const x = rect.left + rect.width / 2;
  const y = rect.top + rect.height / 2;
  const toX = rect.areaLeft + rect.width / 2 + rect.travelX * 0.36;
  const toY = rect.areaTop + rect.height / 2 + rect.travelY * 0.55;
  await command('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
  await command('Input.dispatchMouseEvent', { type: 'mouseMoved', x: toX, y: toY, button: 'left', buttons: 1 });
  await command('Input.dispatchMouseEvent', { type: 'mouseReleased', x: toX, y: toY, button: 'left', buttons: 0, clickCount: 1 });
  try {
    return await wait('the pointer drag persists both axes', async () => {
      const position = await savedPosition();
      return position && Math.abs(position[0] - 0.36) < 0.04 && Math.abs(position[1] - 0.55) < 0.09 && position;
    });
  } catch (error) {
    throw new Error('Mouse drag did not persist both axes: ' + JSON.stringify(await savedPosition()), { cause: error });
  }
}

async function assertPosition(position) {
  let latest;
  try {
    await wait('saved Yumiko position rendered', async () => {
      // A migrated profile can place recovery information above the reading.
      // Bring the actual companion area into view before comparing its position.
      await evaluate('document.querySelector(' + JSON.stringify(companion) + ')?.scrollIntoView({block:"center"})');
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

const appearanceKey = 'fluffytarrot.appearance.v1';
const scaleKey = 'fluffytarrot.yumiko-scale.v1';
const aiToggle = '.manager input[aria-describedby*="yumiko-ai-description"]';
const aiStatus = () => evaluate("window.__TAURI__.core.invoke('get_local_ai_status')");
const aiFixture = process.env.FLUFFYTARROT_DESKTOP_AI_FIXTURE;

async function settings() {
  await click('nav button:last-child');
  await wait('Appearance settings', () => evaluate('Boolean(document.querySelector(".theme-grid"))'));
}

async function setMascot(enabled) {
  const input = "[...document.querySelectorAll('.settings label')].find(label => label.innerText === 'Show furry mascot').querySelector('input')";
  await evaluate(input + '.checked === ' + enabled + ' || ' + input + '.click()');
}

async function checkMigration() {
  await sprite();
  const old = {
    showMascot: false, theme: 'cyberpunk-2077', appearanceMode: 'dark', yumikoStyle: 'capri',
    wallpaperOpacity: 0.41, ornamentIntensity: 0.37,
    custom: { background: '#112233', surface: '#223344', accent: '#ff7788' }
  };
  await evaluate('localStorage.setItem(' + JSON.stringify(appearanceKey) + ', ' + JSON.stringify(JSON.stringify(old)) + ')');
  await closeApp();
  await launch();
  await sprite();
  const migrated = await stored(appearanceKey);
  assert.equal(migrated.schemaVersion, 2);
  assert.equal(migrated.showMascot, true);
  for (const key of Object.keys(old).filter(key => key !== 'showMascot')) assert.deepEqual(migrated[key], old[key]);
  await settings();
  await setMascot(false);
  await closeApp();
  await launch();
  assert.equal((await stored(appearanceKey)).showMascot, false);
  assert.equal(await evaluate('Boolean(document.querySelector(".welcome .companion"))'), false);
  await settings();
  await setMascot(true);
}

const stored = key => evaluate('JSON.parse(localStorage.getItem(' + JSON.stringify(key) + '))');

async function checkRun() {
  await command('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'no-preference' }] });
  const item = 'document.querySelector(' + JSON.stringify(companion) + ')';
  const idle = item + "?.querySelector('.sprite').getAnimations()[0]?.effect.getTiming().iterations === Infinity";
  await wait('one-shot greeting returns to idle', () => evaluate(idle));
  await evaluate(item + '.click()');
  await wait('run visibly starts', () => evaluate(item + '.getAnimations().length > 0'));
  await wait('run and jump return to idle', () => evaluate('!' + item + '.getAnimations().length && (' + idle + ')'));
  await command('Emulation.setEmulatedMedia', { features: [{ name: 'prefers-reduced-motion', value: 'reduce' }] });
}

async function wheelResize(deltaY, steps) {
  const before = await sprite();
  const x = before.left + before.width / 2;
  const y = before.top + before.height / 2;
  await command('Input.dispatchMouseEvent', { type: 'mousePressed', x, y, button: 'left', buttons: 1, clickCount: 1 });
  for (let i = 0; i < steps; i++) {
    await command('Input.dispatchMouseEvent', { type: 'mouseWheel', x, y, deltaY, deltaX: 0, buttons: 1 });
  }
  await command('Input.dispatchMouseEvent', { type: 'mouseReleased', x, y, button: 'left', buttons: 0, clickCount: 1 });
  await wait('left-button wheel resizes Yumiko', async () => {
    const after = await evaluate(spriteProbe);
    return after?.visible && Math.sign(after.width - before.width) === -Math.sign(deltaY);
  });
  assert.equal(await evaluate('scrollY'), 0, 'The page scrolled while resizing Yumiko');
}

async function checkNormalScroll() {
  const bounds = await sprite();
  const x = bounds.left + bounds.width / 2, y = bounds.top + bounds.height / 2;
  const saved = await stored(scaleKey);
  await command('Input.dispatchMouseEvent', { type: 'mouseWheel', x, y, deltaY: 200, deltaX: 0, buttons: 0 });
  await wait('unmodified wheel scrolls the page', () => evaluate('scrollY > 0'));
  assert.equal(await stored(scaleKey), saved);
  await evaluate('window.scrollTo(0,0)');
  await wait('top of Reading', () => evaluate('scrollY === 0'));
}

async function checkLocalizedLayout() {
  for (const locale of ['ru', 'uk', 'en']) {
    await select('.language-control select', locale);
    await click('nav button:nth-child(2)');
    await wait('Reading question', () => evaluate('Boolean(document.querySelector("#reading-question"))'));
    assert(await evaluate("(() => {const panel = document.querySelector('.question-step'); return panel.scrollWidth <= panel.clientWidth + 2})()"), 'Reading text overflowed in ' + locale);
    await settings();
    assert(await evaluate("(() => {const grid = document.querySelector('.theme-grid'); return grid.scrollWidth <= grid.clientWidth + 2})()"), 'Settings theme choices overflowed in ' + locale);
  }
}

async function checkReadingResult() {
  await click('nav button:nth-child(2)');
  const label = (selector, snippet) => '[' + '...document.querySelectorAll(' + JSON.stringify(selector) + ')]' +
    '.find(button => button.innerText.includes(' + JSON.stringify(snippet) + ') && !button.disabled)';
  await evaluate("(() => { const q = document.querySelector('#reading-question'); q.value = 'What should I reflect on about my relationships today?'; q.dispatchEvent(new Event('input', { bubbles: true })); })()");
  await click('.question-step button[type=submit]');
  const skip = await wait('clarification or a spread', () => evaluate("document.querySelector('.question-step .skip-button') ? 'clarification' : document.querySelector('.spread-option') ? 'spread' : null"));
  if (skip === 'clarification') await click('.question-step .skip-button');
  for (const [selector, text] of [['.spread-option','Single Card Reflection'], ['.reading-host button','Review before drawing']]) {
    const button = label(selector, text);
    await wait(text, () => evaluate('Boolean(' + button + ')'));
    await evaluate(button + '.click()');
  }
  await click('.confirmation-step button.primary-button');
  await wait('completed Classic reading visible', () => evaluate('Boolean(document.querySelector(".reading-result .card-position"))'), 20000);
  assert(await evaluate("(() => {const panel = document.querySelector('.reading-result'); return panel.scrollWidth <= panel.clientWidth + 2})()"), 'Reading result overflowed');
  await screenshot('reading-result');
}

async function checkMissingAssets() {
  await settings();
  const checked = 'document.querySelector(' + JSON.stringify(aiToggle) + ').checked';
  await click(aiToggle);
  await wait('explicit opt-in with missing assets', () => evaluate(checked));
  const status = await aiStatus();
  assert.equal(status.modelState, 'not_installed');
  assert.equal(status.runtimeState, 'not_installed');
  assert.equal(status.service.state, 'stopped');
  await click(aiToggle);
  await wait('AI off', () => evaluate('!' + checked));
}

const chatMessages = () => evaluate("(async () => {const conversationId = localStorage.getItem('fluffytarrot.yumiko-chat.selected.v1'); return (await window.__TAURI__.core.invoke('load_yumiko_conversation', { conversationId })).messages})()");

async function checkInstalledAi() {
  const id = await evaluate("window.__TAURI__.app.getIdentifier()");
  assert(/^org\.furryarcana\.majorfix04\.acceptance[0-9]*$/.test(id), 'Use only the build configured for the disposable Major Fix 04 profile');
  const { defaultStoragePath } = await aiStatus();
  assert(defaultStoragePath.split(/[\\/]/).includes(id), 'The AI path belongs to a different profile');
  await closeApp();
  for (const modelFile of ['Qwen3-0.6B-Q2_K.gguf', 'qwen3-0.6b-installed.sha256']) {
    await copyFile(join(resolve(aiFixture), 'models', modelFile), join(defaultStoragePath, 'models', modelFile), constants.COPYFILE_EXCL);
  }
  const runtime = join('runtime', 'llama-b13043');
  await cp(join(resolve(aiFixture), runtime), join(defaultStoragePath, runtime), {
    recursive: true, errorOnExist: true, force: false
  });
  await launch();
  await settings();
  const ready = () => wait('verified model automatically ready', async () => (await aiStatus()).service.state === 'ready', 75000);
  await wait('verified assets are installed', async () => {
    const status = await aiStatus();
    return status.modelState === 'installed' && status.runtimeState === 'installed';
  });
  assert.equal((await aiStatus()).service.state, 'stopped');
  await click(aiToggle);
  await ready();
  console.log('Opt-in automatically started the existing verified model.');
  await closeApp();
  await launch();
  await ready();
  console.log('Persisted opt-in automatically restored the verified model after restart.');
  await settings();
  await click('.chat-launcher > button');
  await wait('Chat composer enabled after verified readiness', () => evaluate('Boolean(document.querySelector("dialog[open] #yumiko-chat-message:not(:disabled)"))'));
  async function send(input) {
    await evaluate("(() => { const q = document.querySelector('#yumiko-chat-message'); q.value = " + JSON.stringify(input) +
      "; q.dispatchEvent(new Event('input', { bubbles: true })); })()");
    await click('dialog button[type=submit]');
  }
  await send('Hello!');
  const reply = await wait('completed local assistant reply', () => evaluate('document.querySelector("dialog .message:not(.user) p")?.innerText'), 65000);
  assert(/\b(hello|hi|welcome|friend)\b/i.test(reply) && !reply.includes('</think>'), 'Expected a useful visible greeting');
  await wait('completed reply persisted', async () => (await chatMessages()).at(-1)?.text === reply);
  await screenshot('chat-completed');
  await send('Tell a long fictional story about a peaceful garden and several friendly animals.');
  await wait('real response generation', () => evaluate("document.querySelector('dialog[open]')?.innerText.includes('Yumiko is replying')"));
  await evaluate('document.querySelector(' + JSON.stringify(aiToggle) + ').click()');
  await wait('disabling stops service and clears inference', async () => {
    const status = await aiStatus();
    return status.service.state === 'stopped' && !status.chatGenerating;
  });
  assert.equal((await chatMessages()).filter(message => message.role === 'assistant').length, 1, 'Cancelled generation wrote another assistant reply');
  console.log('Real pinned AI passed opt-in and restart auto-start, saved greeting, and cancellation on opt-out.');
}

try {
  await copyFile(resolve(binary), exe);
  await launch();
  await checkMigration();
  if (aiFixture) await checkMissingAssets();
  await settings();
  await screenshot('settings');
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
    await checkRun();
  }
  await wait('reduced motion restored', () => evaluate("matchMedia('(prefers-reduced-motion: reduce)').matches"));
  await click('.reading-host .reset-position');
  await wait('reset position rendered', async () => {
    const rect = await sprite();
    return Math.abs(rect.left - rect.areaLeft) < 1 && Math.abs(rect.top - rect.areaTop) < 1;
  });
  const position = await dragYumiko();
  await wheelResize(-120, 5);
  await wheelResize(120, 2);
  const scale = await stored(scaleKey);
  await click('nav button:first-child');
  await assertPosition(position);
  await command('Emulation.setDeviceMetricsOverride', { width: 800, height: 600, deviceScaleFactor: 1.25, mobile: false });
  await assertPosition(position);
  await click('nav button:nth-child(2)');
  await assertPosition(position);
  await screenshot('reading-resized');
  await checkNormalScroll();
  await checkLocalizedLayout();
  await closeApp();
  await launch();
  await assertPosition(position);
  await click('nav button:nth-child(2)');
  await assertPosition(position);
  await screenshot('reading-restored');
  assert.equal(await stored(scaleKey), scale);
  await checkReadingResult();
  if (aiFixture) await checkInstalledAi();
  else console.log('Installed-model smoke requires the separate disposable model fixture.');
  await closeApp();
  console.log('Windows desktop acceptance passed: Archive and Reading, versioned default, all four styles, run, drag, wheel scaling, resize and restart.');
} catch (error) {
  await writeFile(join(screenshotDir, 'acceptance-failure.json'), JSON.stringify({
    error: error.message, node: process.version, webviewProbe,
    exitCode: app?.exitCode, signalCode: app?.signalCode, processOutput,
  }, null, 2));
  throw error;
} finally {
  socket?.close();
  if (app && app.exitCode === null && app.signalCode === null) {
    const stopped = new Promise((done) => app.once('exit', done));
    if (app.kill()) await stopped;
  }
  await rm(fixture, { recursive: true, force: true, maxRetries: 8, retryDelay: 250 });
}
