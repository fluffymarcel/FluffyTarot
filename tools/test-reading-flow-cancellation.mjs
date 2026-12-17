import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { setImmediate as nextTurn } from 'node:timers/promises';
import test from 'node:test';
import vm from 'node:vm';
import ts from 'typescript';

// Execute the actual component script with controlled IPC and lifecycle hooks.
// This covers its async guards, not browser rendering or Svelte scheduling.
const component = readFileSync(new URL('../src/lib/components/ReadingFlow.svelte', import.meta.url), 'utf8');
const script = component.match(/<script lang="ts">([\s\S]*?)<\/script>/)?.[1];
assert.ok(script, 'ReadingFlow script not found');
const ast = ts.createSourceFile('ReadingFlow.ts', script, ts.ScriptTarget.Latest, true);
let body = script;
for (const node of [...ast.statements].reverse()) {
  if (ts.isImportDeclaration(node)) body = body.slice(0, node.getStart(ast)) + body.slice(node.end);
}
body += `
globalThis.hooks = {
  tryExperimental, cancelExperimental, openHistoricalReading, interpretCurrent, newReading,
  setReading(id) {
    session = { requestId: id, snapshot: { readingId: id, spreadId: 'spread' }, analysis: { originalQuestion: id } } as ReadingSessionView;
    result = { outcome: 'complete', locale } as ReadingInterpretation;
    experimentalAvailable = true;
  },
  setLocale(value) { locale = value; },
  setActive(value) { active = value; },
  state() { return { session, result, experimentalResult, experimentalError, experimentalBusy, experimentalInFlight, stage, busy, errorMessage }; }
};`;
const compiled = ts.transpileModule(body, { compilerOptions: { target: ts.ScriptTarget.ES2022, module: ts.ModuleKind.None } }).outputText;

function harness() {
  const calls = [];
  const effects = [];
  const destroy = [];
  let serial = 0;
  let runSettled = true;
  const invoke = (command, args) => {
    if (command === 'reserve_experimental_reading_interpretation') return Promise.resolve(String(++serial));
    if (command === cancel && runSettled) return Promise.resolve();
    if (command === run) runSettled = false;
    const promise = new Promise((resolve, reject) => calls.push({ command, args, resolve, reject, taken: false }));
    return command === run ? promise.finally(() => { runSettled = true; }) : promise;
  };
  const context = {
    $props: () => ({ active: true, locale: 'en' }),
    $state: Object.assign(value => value, { raw: value => value }), $derived: value => value,
    $effect: effect => effects.push(effect),
    onDestroy: callback => destroy.push(callback),
    invoke, yumikoAi: { yumikoAiEnabled: true, generation: 1 },
    ReadingApiError: class extends Error {}, t: (_locale, key) => key,
    contextLabel: () => '', window: { setTimeout, clearTimeout }, console,
  };
  vm.runInNewContext(compiled, context, { filename: 'ReadingFlow.test.js' });
  const navigation = effects.find(effect => effect.toString().includes('!active && experimentalBusy'));
  assert.ok(navigation, 'navigation invalidation effect missing');
  return {
    hooks: context.hooks, calls,
    locale(value) { context.hooks.setLocale(value); effects.filter(effect => effect.toString().includes('restoreError')).forEach(effect => effect()); },
    navigate(value) { context.hooks.setActive(value); navigation(); },
    destroy() { destroy.forEach(callback => callback()); },
    take(command) {
      const call = calls.find(item => item.command === command && !item.taken);
      assert.ok(call, 'Missing IPC: ' + command);
      call.taken = true;
      return call;
    },
    count(command) { return calls.filter(item => item.command === command).length; },
  };
}
const run = 'run_experimental_reading_interpretation';
const cancel = 'cancel_experimental_reading_interpretation';
const restore = 'restore_reading_state';
const interpret = 'interpret_snapshot';
const session = id => ({ requestId: id, snapshot: { readingId: id, spreadId: 'spread' }, analysis: { originalQuestion: id } });
const answer = id => ({ readingId: id, locale: 'en', answer: id });

async function finishRestore(h, pending, id) {
  h.take(restore).resolve(session(id));
  await nextTurn();
  h.take(interpret).resolve({ outcome: 'complete', locale: 'en' });
  await pending;
}

test('A navigation rejects a late response and drains cancellation', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const pending = h.hooks.tryExperimental();
  await nextTurn();
  const a = h.take(run);
  h.navigate(false);
  const stop = h.take(cancel);
  a.resolve(answer('A'));
  await nextTurn();
  assert.equal(h.hooks.state().experimentalResult, null);
  assert.equal(h.hooks.state().experimentalInFlight, true);
  stop.resolve();
  await pending;
  assert.equal(h.hooks.state().experimentalInFlight, false);
});

test('B switching waits for cancellation and only displays B', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const pendingA = h.hooks.tryExperimental();
  await nextTurn();
  const a = h.take(run);
  const switching = h.hooks.openHistoricalReading('B');
  const stop = h.take(cancel);
  await finishRestore(h, switching, 'B');
  await h.hooks.tryExperimental();
  assert.equal(h.count(run), 1);
  a.resolve(answer('A'));
  await nextTurn();
  assert.equal(h.hooks.state().experimentalResult, null);
  stop.resolve();
  await pendingA;
  const pendingB = h.hooks.tryExperimental();
  await nextTurn();
  h.take(run).resolve(answer('B'));
  await pendingB;
  assert.equal(h.hooks.state().experimentalResult.readingId, 'B');
});

test('C rapid history switches ignore out-of-order restores and inference', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const pendingA = h.hooks.tryExperimental();
  await nextTurn();
  const a = h.take(run);
  const pendingB = h.hooks.openHistoricalReading('B');
  const b = h.take(restore);
  const stop = h.take(cancel);
  const pendingC = h.hooks.openHistoricalReading('C');
  await finishRestore(h, pendingC, 'C');
  b.resolve(session('B'));
  await pendingB;
  a.resolve(answer('A')); stop.resolve();
  await pendingA;
  assert.equal(h.hooks.state().session.snapshot.readingId, 'C');
  assert.equal(h.hooks.state().experimentalResult, null);
  assert.equal(h.count(interpret), 1);
});

test('D failure, cancellation and retry do not overlap', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const failed = h.hooks.tryExperimental();
  await nextTurn();
  h.take(run).reject(new Error('simulated failure'));
  await failed;
  assert.ok(h.hooks.state().experimentalError);
  assert.equal(h.hooks.state().experimentalBusy, false);
  const cancelled = h.hooks.tryExperimental();
  await nextTurn();
  const request = h.take(run);
  h.hooks.cancelExperimental();
  const stop = h.take(cancel);
  await h.hooks.tryExperimental();
  assert.equal(h.count(run), 2);
  request.resolve(answer('A')); stop.resolve();
  await cancelled;
  assert.equal(h.hooks.state().experimentalResult, null);
  const retry = h.hooks.tryExperimental();
  await nextTurn();
  h.take(run).resolve(answer('A'));
  await retry;
  assert.equal(h.hooks.state().experimentalResult.readingId, 'A');
});

test('E destruction invalidates late responses; remount starts independently', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const pending = h.hooks.tryExperimental();
  await nextTurn();
  const a = h.take(run);
  h.destroy();
  const stop = h.take(cancel);
  a.resolve(answer('A')); stop.resolve();
  await pending;
  assert.equal(h.hooks.state().experimentalResult, null);
  const remounted = harness();
  remounted.hooks.setReading('B');
  const next = remounted.hooks.tryExperimental();
  await nextTurn();
  remounted.take(run).resolve(answer('B'));
  await next;
  assert.equal(remounted.hooks.state().experimentalResult.readingId, 'B');
});


test('restore E locale refresh A cannot replace selected B', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const old = h.hooks.interpretCurrent(true);
  const a = h.take(restore);
  const next = h.hooks.openHistoricalReading('B');
  await finishRestore(h, next, 'B');
  a.resolve(session('A'));
  await old;
  assert.equal(h.hooks.state().session.snapshot.readingId, 'B');
  assert.equal(h.count(interpret), 1);
});

test('restore F reverse A B C preserves C', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const first = h.hooks.interpretCurrent(true);
  const a = h.take(restore);
  const second = h.hooks.openHistoricalReading('B');
  const b = h.take(restore);
  const third = h.hooks.openHistoricalReading('C');
  await finishRestore(h, third, 'C');
  b.resolve(session('B')); a.resolve(session('A'));
  await Promise.all([first, second]);
  assert.equal(h.hooks.state().session.snapshot.readingId, 'C');
  assert.equal(h.count(interpret), 1);
});

test('restore G stale failure cannot replace a valid selection', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const old = h.hooks.interpretCurrent(true);
  const a = h.take(restore);
  const next = h.hooks.openHistoricalReading('B');
  await finishRestore(h, next, 'B');
  a.reject(new Error('obsolete failure'));
  await old;
  assert.equal(h.hooks.state().session.snapshot.readingId, 'B');
  assert.equal(h.hooks.state().stage, 'reading');
});

test('restore H stale cleanup cannot clear current busy state', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const old = h.hooks.interpretCurrent(true);
  const a = h.take(restore);
  const next = h.hooks.openHistoricalReading('B');
  const b = h.take(restore);
  a.resolve(session('A')); await old;
  assert.equal(h.hooks.state().busy, true);
  b.resolve(session('B')); await nextTurn();
  h.take(interpret).resolve({ outcome: 'complete', locale: 'en' });
  await next;
  assert.equal(h.hooks.state().busy, false);
  assert.equal(h.hooks.state().session.snapshot.readingId, 'B');
});

test('failed current restore preserves the previously valid reading', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const next = h.hooks.openHistoricalReading('B');
  h.take(restore).reject(new Error('failed'));
  await next;
  assert.equal(h.hooks.state().session.snapshot.readingId, 'A');
  assert.equal(h.hooks.state().stage, 'reading');
});

test('V6 locale switching during restore and after failure never issues automatic requests', async () => {
  const h = harness();
  h.hooks.setReading('A');
  const pending = h.hooks.openHistoricalReading('B');
  h.locale('ru');
  assert.equal(h.count(restore), 1);
  h.take(restore).resolve(session('B'));
  await nextTurn();
  h.locale('uk');
  h.take(interpret).reject(new Error('missing language'));
  await pending;
  for (const locale of ['en','ru','uk','en','uk']) h.locale(locale);
  assert.equal(h.count(restore), 1);
  assert.equal(h.count(interpret), 1);
  assert.equal(h.hooks.state().session.snapshot.readingId, 'A');
  const retry = h.hooks.interpretCurrent(true);
  h.take(restore).resolve(session('A'));
  await nextTurn();
  h.take(interpret).resolve({ outcome: 'complete', locale: 'uk' });
  await retry;
  assert.equal(h.count(restore), 2);
  const next = h.hooks.openHistoricalReading('C');
  await finishRestore(h, next, 'C');
  assert.equal(h.hooks.state().session.snapshot.readingId, 'C');
});
test('V6 locale during successful restore and inference does not restart or cancel work', async () => {
  const h = harness();
  const pending = h.hooks.openHistoricalReading('A');
  h.locale('ru');
  await finishRestore(h, pending, 'A');
  h.locale('en');
  h.hooks.setReading('A');
  const generation = h.hooks.tryExperimental();
  await nextTurn();
  const work = h.take(run);
  h.locale('uk');
  assert.equal(h.count(restore), 1);
  assert.equal(h.count(interpret), 1);
  assert.equal(h.count(run), 1);
  assert.equal(h.count(cancel), 0);
  work.resolve(answer('A'));
  await generation;
  assert.equal(h.hooks.state().session.snapshot.readingId, 'A');
});
