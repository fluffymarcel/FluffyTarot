import assert from 'node:assert/strict';
import { writeFile } from 'node:fs/promises';
import { join } from 'node:path';
import { setTimeout as sleep } from 'node:timers/promises';

const [port, output, scale, locale, phase = 'controls'] = process.argv.slice(2);
assert(port && output && scale && locale,
  'Usage: node tools/appearance-acceptance.mjs <CDP port> <output> <device scale> <locale> [controls|restart|legacy]');
const targets = await (await fetch('http://127.0.0.1:' + port + '/json/list')).json();
const target = targets.find(({ type, url }) => type === 'page' && /^https?:\/\/tauri\.localhost/.test(url));
assert(target, 'No native Tauri WebView on the supplied loopback port');
const socket = new WebSocket(target.webSocketDebuggerUrl);
await new Promise((resolve, reject) => {
  socket.addEventListener('open', resolve, { once: true });
  socket.addEventListener('error', reject, { once: true });
});
const requests = new Map();
let sequence = 0;
socket.addEventListener('message', ({ data }) => {
  const response = JSON.parse(data);
  requests.get(response.id)?.(response);
});

function call(method, params = {}) {
  return new Promise((resolve, reject) => {
    const id = ++sequence;
    const timeout = setTimeout(() => {
      requests.delete(id);
      reject(new Error('WebView timeout: ' + method));
    }, 12_000);
    requests.set(id, response => {
      clearTimeout(timeout);
      requests.delete(id);
      if (response.error) reject(new Error(response.error.message));
      else resolve(response.result);
    });
    socket.send(JSON.stringify({ id, method, params }));
  });
}

async function ev(expression) {
  const { result, exceptionDetails } = await call('Runtime.evaluate', { expression, awaitPromise: true, returnByValue: true });
  if (exceptionDetails) throw new Error(exceptionDetails.exception?.description ?? exceptionDetails.text);
  return result.value;
}

async function wait(query, timeout = 12_000) {
  const deadline = Date.now() + timeout;
  while (Date.now() < deadline) {
    const value = await ev(query);
    if (value) return value;
    await sleep(100);
  }
  throw new Error('Timed out: ' + query);
}

async function click(selector) {
  const target = element(selector);
  await wait('!!' + target);
  await ev(target + '.click()');
}


const scope = '.appearance-group';
const scaleInput = '#ornament-scale';
const intensityInput = '#ornament-intensity';
const layer = '.ornament-canvas .ornament-layer';
const options = '.ornament-options';
const styles = ['floral', 'celestial', 'lightning', 'neon', 'minimal', 'paw-trails', 'paws-and-hearts',
  'kitten-garden', 'unicorn-dreams', 'pastel-magic'];
const themes = ['lavender-sky', 'moonlit-ink', 'rose-quartz', 'forest-oracle',
  'cyberpunk-neon', 'cyberpunk-2077', 'high-contrast', 'custom'];
const element = selector => 'document.querySelector(' + JSON.stringify(selector) + ')';
async function input(selector, value, event) {
  await wait('!!' + element(selector));
  await ev('(()=>{const control=' + element(selector) + ';control.value=' + JSON.stringify(String(value))
    + ';control.dispatchEvent(new Event(' + JSON.stringify(event) + ',{ bubbles:true }));})()');
}
const choose = (name, value) => click('input[name="' + name + '"][value="' + value + '"]');
const current = () => ev('JSON.parse(localStorage.getItem("fluffytarrot.appearance.v1"))');
const getValue = selector => ev(element(selector) + '.value');
const getStyle = () => ev(element(layer) + '.dataset.ornament');
const opacity = () => ev('Number(getComputedStyle(' + element(layer) + ').opacity)');
const previewSize = () => ev(element(layer + ' .top-left') + '.getBoundingClientRect().width');
async function open() {
  await click('nav button:nth-child(5)');
  await wait('!!' + element(scaleInput));
  await input('.language-control select', locale, 'change');
  assert.equal(await ev('devicePixelRatio'), Number(scale));
}
async function screenshot(name, selector, crop = false) {
  await ev(element(selector) + '.scrollIntoView({block:"start"})');
  await sleep(200);
  const params = { format: 'png', fromSurface: true };
  if (crop) {
    params.clip = await ev('(()=>{const rect=' + element(selector) + '.getBoundingClientRect();'
      + 'return {x:rect.left+scrollX,y:rect.top+scrollY,width:rect.width,height:rect.height,scale:1};})()');
    params.captureBeyondViewport = true;
  }
  const frame = await call('Page.captureScreenshot', params);
  await writeFile(join(output, name + '.png'), Buffer.from(frame.data, 'base64'));
}
async function expectLayout() {
  const errors = await ev("(" + (() => {
    const errors = [];
    const width = document.documentElement.clientWidth;
    if (document.documentElement.scrollWidth > width + 1) errors.push('document overflows');
    for (const label of document.querySelectorAll('.ornament-label, .theme-choice > span:last-child')) {
      const outer = label.closest('label').getBoundingClientRect();
      const range = document.createRange();
      range.selectNodeContents(label);
      if ([...range.getClientRects()].some(rect => rect.right > outer.right + 1 || rect.left < outer.left - 1)) {
        errors.push(label.textContent);
      }
    }
    const headerLayer = document.querySelector('.ornament-layer.header');
    const header = headerLayer?.getBoundingClientRect();
    const controls = document.querySelector('.topline-controls').getBoundingClientRect();
    if (header && header.right > controls.left + 1) errors.push('header ornament overlaps controls');
    if (headerLayer) {
      const corners = [...headerLayer.querySelectorAll('svg')].filter(svg => svg.getClientRects().length)
        .map(svg => svg.getBoundingClientRect());
      if (corners.some(rect => rect.top < header.top - 1 || rect.bottom > header.bottom + 1)) {
        errors.push('header ornament clips vertically');
      }
      if (corners.length === 2 && corners[0].right > corners[1].left + 1) errors.push('header corners overlap');
    }
    const nav = document.querySelector('.rail nav').getBoundingClientRect();
    for (const slot of document.querySelectorAll('.side-slot')) {
      if (!slot.getClientRects().length) continue;
      const rect = slot.getBoundingClientRect();
      if (rect.left < nav.right - 1 && rect.right > nav.left + 1) errors.push('gutter overlaps navigation');
    }
    if (document.querySelector('.ornament-canvas').textContent.trim()) errors.push('preview contains text');
    return errors;
  }).toString() + ")()");
  assert.deepEqual(errors, []);
}

try {
  const profile = await ev('window.__TAURI__.path.appDataDir()');
  assert.match(profile, /[\\/]org\.furryarcana\.appearance07\.[a-z0-9-]+[\\/]?$/,
    'Launch a disposable appearance07 Tauri build before running this test');
  await open();
  if (phase === 'legacy') {
    const key = JSON.stringify('fluffytarrot.appearance.v1');
    const legacy = { schemaVersion: 2, theme: 'forest-oracle', ornamentStyle: 'neon',
      ornamentIntensity: 0.23, showMascot: false, yumikoStyle: 'unicorn' };
    for (const [stored, expected] of [[undefined, 100], [0, 50], [999, 200], ['120', 100]]) {
      await ev('localStorage.setItem(' + key + ', ' + JSON.stringify(JSON.stringify({ ...legacy, ornamentScale: stored })) + ')');
      await call('Page.reload');
      await wait("!!document.querySelector('nav button') && !document.querySelector('.settings')");
      await open();
      assert.equal(await getValue(scaleInput), String(expected));
      assert.equal(await getValue(intensityInput), '23');
      assert.equal(await getStyle(), 'neon');
      assert.equal(await ev("document.querySelector('.app-shell').dataset.theme"), 'forest-oracle');
      assert.equal(await getValue('.companion-options select'), 'unicorn');
      assert.equal(await ev(element(options + ' input') + '.checked'), true);
    }
    console.log('PASS legacy preference defaults, range clamping, and preserved selections', scale);
  } else if (phase === 'restart') {
    assert.equal(await getValue(scaleInput), '173');
    assert.equal(await getValue(intensityInput), '64');
    assert.equal(await getStyle(), 'unicorn-dreams');
    assert.equal((await current()).theme, 'cyberpunk-2077');
    assert.equal((await current()).appearanceMode, 'dark');
    assert.equal((await current()).yumikoStyle, 'misty');
    assert.equal((await current()).showMascot, false);
    assert.equal((await current()).showOrnaments, false);
    assert.equal(await ev("document.querySelectorAll('.rail .ornament-layer,.topline .ornament-layer').length"), 0);
    await click(options + ' button');
    assert.equal(await getValue(scaleInput), '100');
    assert.equal(await getValue(intensityInput), '48');
    assert.equal(await getStyle(), 'floral');
    assert.equal((await current()).showOrnaments, false);
    assert.equal((await current()).theme, 'cyberpunk-2077');
    assert.equal((await current()).yumikoStyle, 'misty');
    await click(options + ' input');
    await expectLayout();
    await screenshot('reset-' + locale + '-' + scale, '.ornament-grid');
    console.log('PASS restart, combined reset, visibility, and unrelated preference preservation', scale);
  } else {
    const mascot = '.companion-options .check-row:nth-child(2) input';
    if (!(await ev(element(mascot) + '.checked'))) await click(mascot);
    await input('.companion-options select', 'main', 'change');
    await choose('theme', 'lavender-sky');
    await input(scope + ' .appearance-select select', 'light', 'change');
    await choose('ornament-style', 'unicorn-dreams');
    await click(options + ' button');
    assert.equal(await getValue(scaleInput), '100');
    assert.equal(await getValue(intensityInput), '48');
    await choose('ornament-style', 'unicorn-dreams');
    await expectLayout();
    await screenshot('after-' + locale + '-' + scale, '.ornament-grid');

    for (const style of styles) {
      await choose('ornament-style', style);
      assert.equal(await getStyle(), style);
      assert.equal(await ev("document.querySelector('.topline .ornament-layer').dataset.ornament"), style);
      assert.equal(await ev("document.querySelector('.rail .ornament-layer').dataset.ornament"), style);
    }
    await choose('ornament-style', 'unicorn-dreams');
    const target = 'input[name=ornament-style][value=unicorn-dreams]';
    await ev(element(target) + '.focus()');
    await call('Input.dispatchKeyEvent', { type: 'keyDown', key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39 });
    await call('Input.dispatchKeyEvent', { type: 'keyUp', key: 'ArrowRight', code: 'ArrowRight', windowsVirtualKeyCode: 39 });
    assert.equal(await getStyle(), 'pastel-magic');
    assert.equal(await ev("getComputedStyle(document.activeElement.closest('label')).outlineStyle"), 'solid');

    await input(scaleInput, 50, 'input');
    const lowWidth = await previewSize();
    const startingOpacity = await opacity();
    await input(scaleInput, 200, 'input');
    const highWidth = await previewSize();
    assert.ok(highWidth > lowWidth * 2, 'Live size did not grow');
    assert.equal(await opacity(), startingOpacity);
    assert.equal(await ev(element('output[for=ornament-scale]') + '.textContent.trim()'), '200%');
    await input(intensityInput, 0, 'input');
    assert.equal(await opacity(), 0);
    await input(intensityInput, 100, 'input');
    assert.equal(await opacity(), 1);
    assert.equal(await previewSize(), highWidth);
    assert.equal(await ev(element('output[for=ornament-intensity]') + '.textContent.trim()'), '100%');
    await click(options + ' input');
    assert.equal(await ev("document.querySelectorAll('.rail .ornament-layer,.topline .ornament-layer').length"), 0);
    assert.equal(await getValue(scaleInput), '200');
    await click(options + ' input');

    for (const theme of themes) {
      await choose('theme', theme);
      assert.equal(await ev("document.querySelector('.app-shell').dataset.theme"), theme);
      await expectLayout();
    }
    await input(scope + ' .appearance-select select', 'system', 'change');
    for (const scheme of ['dark', 'light']) {
      await call('Emulation.setEmulatedMedia', {features: [{name: 'prefers-color-scheme', value: scheme}]});
      await wait("document.querySelector('.app-shell').dataset.colorScheme === " + JSON.stringify(scheme));
    }
    assert.equal((await current()).appearanceMode, 'system');
    await input(scope + ' .appearance-select select', 'dark', 'change');
    await choose('theme', 'cyberpunk-neon');
    await screenshot('neon-' + locale + '-' + scale, '.ornament-grid');
    await choose('theme', 'cyberpunk-2077');
    await screenshot('cyberpunk-' + locale + '-' + scale, '.ornament-grid');
    await expectLayout();
    await screenshot('top-' + locale + '-' + scale, '.topline', true);

    for (const width of [600, 480]) {
      await call('Emulation.setDeviceMetricsOverride', {
        width, height: 740, deviceScaleFactor: Number(scale), mobile: false,
      });
      await wait('innerWidth === ' + width);
      await expectLayout();
      const grid = await ev('(' + (() => {
        const cards = [...document.querySelectorAll('.ornament-choice')].map(card => card.getBoundingClientRect());
        return { tracks: new Set(cards.map(card => Math.round(card.left))).size, width: document.documentElement.clientWidth };
      }).toString() + ')()');
      assert.ok(grid.tracks >= 1 && grid.tracks <= (width === 600 ? 2 : 1), JSON.stringify(grid));
      await screenshot('narrow-' + width + '-' + locale + '-' + scale, '.ornament-grid');
    }
    await call('Emulation.clearDeviceMetricsOverride');

    await choose('ornament-style', 'unicorn-dreams');
    await input(scaleInput, 173, 'input');
    await input(intensityInput, 64, 'input');
    await input('#yumiko-appearance-title + .companion-settings select', 'misty', 'change');
    if (await ev(element(mascot) + '.checked')) await click(mascot);
    await click(options + ' input');
    assert.equal((await current()).showOrnaments, false);
    const size=await ev('({ width: innerWidth, height: innerHeight })');
    console.log('PASS ten ornaments, eight themes, three modes, keyboard, independent sliders, and wrapping', scale, JSON.stringify(size));
  }
} finally {
  socket.close();
}
