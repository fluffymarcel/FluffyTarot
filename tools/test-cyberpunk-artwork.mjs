import assert from 'node:assert/strict';
import { createHash } from 'node:crypto';
import { cpSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, realpathSync, rmSync, symlinkSync, unlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { pathToFileURL } from 'node:url';
import { crc32, deflateSync } from 'node:zlib';
import { cyberpunkArtwork, expectedCardIds, loadPrivateArtwork } from './cyberpunk-artwork.mjs';

const csv = readFileSync(new URL('../docs/CYBERPUNK_GAME_ART_INVENTORY.csv', import.meta.url), 'utf8');
const canonical = JSON.parse(readFileSync(new URL('../content/decks/heartspun_tarot.json', import.meta.url), 'utf8')).cardIds;
const ids = expectedCardIds(csv, canonical);

function chunk(type, data) {
  const header = Buffer.alloc(8);
  header.writeUInt32BE(data.length);
  header.write(type, 4);
  const checksum = Buffer.alloc(4);
  checksum.writeUInt32BE(crc32(Buffer.concat([header.subarray(4), data])));
  return Buffer.concat([header, data, checksum]);
}

function fixturePng(value, width = 100) {
  const height = 120;
  const descriptor = Buffer.alloc(13);
  descriptor.writeUInt32BE(width);
  descriptor.writeUInt32BE(height, 4);
  descriptor[8] = 8;
  const scanlines = Buffer.alloc((width + 1) * height, value);
  for (let y = 0; y < height; y++) scanlines[y * (width + 1)] = 0;
  return Buffer.concat([Buffer.from('89504e470d0a1a0a', 'hex'), chunk('IHDR', descriptor),
    chunk('IDAT', deflateSync(scanlines)), chunk('IEND', Buffer.alloc(0))]);
}

function sha256(bytes) { return createHash('sha256').update(bytes).digest('hex'); }

function withFixture(callback) {
  const root = mkdtempSync(join(realpathSync(tmpdir()), 'fluffy-cyberpunk-'));
  const cards = ids.map((id, index) => {
    const file = id + '.png';
    const bytes = fixturePng(index);
    writeFileSync(join(root, file), bytes);
    return {
      id, file, width: 100, height: 120, sha256: sha256(bytes),
      source: 'Generated validation fixture', attribution: 'Test fixture',
      permission: 'Test only', verifiedOriginal: true,
    };
  });
  const save = () => writeFileSync(join(root, 'manifest.json'), JSON.stringify({ version: 1, cards }));
  try { save(); callback(root, cards, save); }
  finally { rmSync(root, { recursive: true, force: true }); }
}

test('inventory covers exactly the 22 Major Arcana and 16 canonical court cards', () => {
  assert.equal(ids.filter(id => id.startsWith('major-')).length, 22);
  assert.equal(ids.filter(id => id.endsWith('-king')).length, 4);
  assert.equal(ids.filter(id => /^minor-.*-(page|knight|queen)$/.test(id)).length, 12);
  assert.throws(() => expectedCardIds(csv.replace(ids[1], ids[0]), canonical), /38 canonical/);
  assert.throws(() => expectedCardIds(csv.replace('minor-cups-king', 'minor-cups-ace'), canonical), /38 canonical/);
});

test('public build emits exactly the mapped WebPs and CI rejects private mode', () => {
  const plugin = cyberpunkArtwork({ enabled: false, ci: true, command: 'build' });
  const module = plugin.resolveId('virtual:cyberpunk-artwork');
  const emitted = new Map();
  const result = plugin.load.call({ emitFile({ name, source }) {
    assert.ok(!emitted.has(name));
    emitted.set(name, source);
    return emitted.size.toString();
  } }, module);
  assert.equal(emitted.size, 38);
  for (const id of ids) {
    const file = 'cyberpunk-' + id + '.webp';
    assert.deepEqual(emitted.get(file), readFileSync(new URL('../assets/tarot/cyberpunk-2077/exports/' + id + '.webp', import.meta.url)));
    assert.ok(result.includes(JSON.stringify(id)));
  }
  assert.throws(() => cyberpunkArtwork({ enabled: true, ci: true, command: 'build' }), /explicit local/);
  assert.throws(() => cyberpunkArtwork({ enabled: true, ci: false, command: 'serve' }), /explicit local/);
  const privatePlugin = cyberpunkArtwork({ enabled: true, ci: false, command: 'build' });
  assert.throws(() => privatePlugin.configResolved({ root: process.cwd(), build: { outDir: 'dist' } }), /private-artwork/);
  assert.throws(() => plugin.configResolved({ root: process.cwd(), build: { outDir: 'private-artwork/cyberpunk-dist' } }), /cannot overwrite/);
});

test('a complete manifest returns one verified file for every card', () => {
  withFixture(root => {
    assert.deepEqual(loadPrivateArtwork(root, ids).map(asset => asset.id), ids);
  });
});

test('an incomplete manifest and an unverified placeholder cannot enable the deck', () => {
  withFixture((root, cards, save) => {
    const last = cards.pop();
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /cover all 38/);
    cards.push(last);
    cards[0].verifiedOriginal = false;
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /Original artwork/);
  });
});

test('missing files, duplicate mappings and duplicate image bytes are rejected', () => {
  withFixture((root, cards, save) => {
    const originalId = cards[1].id;
    cards[1].id = cards[0].id;
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /one canonical/);
    cards[1].id = originalId;
    const first = readFileSync(join(root, cards[0].file));
    writeFileSync(join(root, cards[1].file), first);
    cards[1].sha256 = cards[0].sha256;
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /Duplicate artwork/);
    unlinkSync(join(root, cards[1].file));
    assert.throws(() => loadPrivateArtwork(root, ids), /ENOENT/);
  });
});

test('image signature, dimensions and hash are independently checked', () => {
  withFixture((root, cards, save) => {
    const a = cards[0];
    const path = join(root, a.file);
    writeFileSync(path, 'invalid image');
    assert.throws(() => loadPrivateArtwork(root, ids), /PNG signature/);
    writeFileSync(path, fixturePng(0, 1));
    assert.throws(() => loadPrivateArtwork(root, ids), /dimensions/);
    writeFileSync(path, fixturePng(0));
    a.width++;
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /Dimensions differ/);
    a.width--;
    a.sha256 = '0'.repeat(64);
    save();
    assert.throws(() => loadPrivateArtwork(root, ids), /SHA-256 differs/);
  });
});

test('Vite emits all 38 fixture PNGs only into the private frontend', async () => {
  const root = mkdtempSync(join(realpathSync(tmpdir()), 'fluffy-private-vite-'));
  try {
    withFixture(assets => cpSync(assets, join(root, 'private-artwork/cyberpunk'), { recursive: true }));
    mkdirSync(join(root, 'tools'));
    mkdirSync(join(root, 'docs'));
    mkdirSync(join(root, 'content/decks'), { recursive: true });
    cpSync(new URL('./cyberpunk-artwork.mjs', import.meta.url), join(root, 'tools/cyberpunk-artwork.mjs'));
    writeFileSync(join(root, 'docs/CYBERPUNK_GAME_ART_INVENTORY.csv'), csv);
    writeFileSync(join(root, 'content/decks/heartspun_tarot.json'), JSON.stringify({ cardIds: canonical }));
    writeFileSync(join(root, 'index.html'), '<script type="module" src="/entry.mjs"></script>');
    writeFileSync(join(root, 'entry.mjs'), "import art from 'virtual:cyberpunk-artwork'; document.title = JSON.stringify(art);");
    const { cyberpunkArtwork: fixturePlugin } = await import(pathToFileURL(join(root, 'tools/cyberpunk-artwork.mjs')));
    const { build } = await import('vite');
    await build({
      configFile: false, root, logLevel: 'error',
      plugins: [fixturePlugin({ enabled: true, ci: false, command: 'build' })],
    });
    const output = join(root, 'private-artwork/cyberpunk-dist/assets');
    const files = readdirSync(output);
    assert.equal(files.filter(file => file.endsWith('.png')).length, 38);
    const bundle = readFileSync(join(output, files.find(file => file.endsWith('.js'))), 'utf8');
    for (const id of ids) {
      const file = files.find(name => name.startsWith(`cyberpunk-${id}-`) && name.endsWith('.png'));
      assert.ok(file, id);
      assert.ok(bundle.includes(file), id);
      assert.deepEqual(readFileSync(join(output, file)), readFileSync(join(root, 'private-artwork/cyberpunk', id + '.png')));
    }
    // A public build must fail rather than packaging the fixture PNGs as public artwork.
    await assert.rejects(() => build({
      configFile: false, root, logLevel: 'silent',
      plugins: [fixturePlugin({ enabled: false, ci: true, command: 'build' })],
    }), /manifest\.json/);
    const redirect = join(root, 'private-artwork/cyberpunk-dist');
    rmSync(redirect, { recursive: true });
    symlinkSync(join(root, 'dist'), redirect, process.platform === 'win32' ? 'junction' : 'dir');
    assert.throws(
      () => fixturePlugin({ enabled: true, ci: false, command: 'build' }).configResolved({
        root, build: { outDir: 'private-artwork/cyberpunk-dist' },
      }),
      /redirected directory/,
    );
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
