import assert from 'node:assert/strict';
import { test, after } from 'node:test';
import { createServer } from 'vite';

const server = await createServer({ configFile: false, server: { middlewareMode: true }, appType: 'custom' });
after(() => server.close());
const appearance = await server.ssrLoadModule('/src/lib/appearance.ts');

test('explicit modes and system resolution survive storage reload', () => {
  const values = new Map();
  const storage = { getItem: key => values.get(key) ?? null, setItem: (key, value) => values.set(key, value) };
  for (const mode of ['system', 'light', 'dark']) {
    const preferences = { ...appearance.DEFAULT_APPEARANCE, appearanceMode: mode, theme: 'forest-oracle' };
    appearance.saveAppearance(storage, preferences);
    const restored = appearance.loadAppearance(storage);
    assert.equal(restored.appearanceMode, mode);
    assert.equal(restored.theme, 'forest-oracle');
    for (const system of ['light', 'dark']) {
      assert.equal(appearance.resolveAppearanceMode(restored.appearanceMode, system), mode === 'system' ? system : mode);
    }
  }
  values.set(appearance.APPEARANCE_STORAGE_KEY, JSON.stringify({ schemaVersion: 2, appearanceMode: 'invalid' }));
  assert.equal(appearance.loadAppearance(storage).appearanceMode, 'system');
});

test('2077 opens dark and remains distinct from Neon in both schemes', () => {
  assert.deepEqual(appearance.appearanceThemePatch('cyberpunk-2077'), { theme: 'cyberpunk-2077', appearanceMode: 'dark' });
  assert.deepEqual(appearance.appearanceThemePatch('cyberpunk-neon'), { theme: 'cyberpunk-neon' });
  for (const scheme of ['light', 'dark']) {
    const city = appearance.appearanceStyle('cyberpunk-2077', scheme, appearance.DEFAULT_APPEARANCE.custom);
    const neon = appearance.appearanceStyle('cyberpunk-neon', scheme, appearance.DEFAULT_APPEARANCE.custom);
    assert.match(city, new RegExp('color-scheme:' + scheme));
    assert.notEqual(city, neon);
    if (scheme === 'dark') {
      assert.match(city, /--color-background:#080206/);
      assert.match(city, /--color-surface-primary:#170d16/);
      assert.match(city, /--color-accent-primary:#ff003c/);
    }
  }
});
