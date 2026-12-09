import assert from 'node:assert/strict';
import test from 'node:test';
import { assetAction } from '../src/lib/ai-lifecycle.ts';

test('install, verify, delete and re-download for either managed asset', () => {
  const states = ['unavailable', 'not_installed', 'downloading', 'failed', 'downloading', 'verifying', 'installed', 'deleting', 'not_installed', 'downloaded'];
  assert.deepEqual(states.map(assetAction), [null, 'download', 'cancel', 'retry', 'cancel', 'cancel', 'delete', null, 'download', 'delete']);
});
