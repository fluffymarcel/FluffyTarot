import { createHash } from 'node:crypto';
import { spawnSync } from 'node:child_process';
import { lstatSync, readFileSync, realpathSync } from 'node:fs';
import { join, relative, resolve } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';
import { crc32 } from 'node:zlib';

const project = fileURLToPath(new URL('../', import.meta.url));
const moduleId = 'virtual:cyberpunk-artwork';
const privateOutput = 'private-artwork/cyberpunk-dist';
const maxBytes = 12 * 1024 * 1024;
const pngSignature = Buffer.from('89504e470d0a1a0a', 'hex');

export function expectedCardIds(csv, canonicalIds) {
  const expected = canonicalIds.filter(id => id.startsWith('major-')
    || /^minor-(?:cups|pentacles|swords|wands)-(?:page|knight|queen|king)$/.test(id));
  const ids = csv.trim().split(/\r?\n/).slice(1).map(row => {
    const [deck, id] = row.split(',', 2);
    if (deck !== 'cyberpunk_2077_game') throw new Error('Unexpected Cyberpunk inventory deck ID.');
    return id;
  });
  if (ids.length !== 38 || expected.length !== 38 || new Set(ids).size !== 38
    || expected.some(id => !ids.includes(id))) {
    throw new Error('The Cyberpunk inventory must match the 38 canonical Major Arcana and court cards.');
  }
  return ids;
}

function pngDimensions(bytes) {
  if (!bytes.subarray(0, 8).equals(pngSignature)) throw new Error('Invalid PNG signature.');
  let dimensions;
  let imageData = false;
  for (let offset = 8; offset + 12 <= bytes.length;) {
    const length = bytes.readUInt32BE(offset);
    const end = offset + length + 12;
    if (end > bytes.length) break;
    const type = bytes.toString('ascii', offset + 4, offset + 8);
    if (crc32(bytes.subarray(offset + 4, end - 4)) !== bytes.readUInt32BE(end - 4)) {
      throw new Error('Invalid PNG chunk checksum.');
    }
    if (offset === 8) {
      if (type !== 'IHDR' || length !== 13) throw new Error('Invalid PNG header.');
      const width = bytes.readUInt32BE(offset + 8);
      const height = bytes.readUInt32BE(offset + 12);
      if (width < 100 || height < 100 || width * height > 24_000_000) {
        throw new Error('PNG dimensions are outside the artwork limits.');
      }
      dimensions = { width, height };
    }
    if (type === 'acTL') throw new Error('Cyberpunk artwork must be a still image.');
    if (type === 'IDAT' && length) imageData = true;
    if (type === 'IEND' && length === 0 && imageData && dimensions && end === bytes.length) return dimensions;
    offset = end;
  }
  throw new Error('Incomplete PNG image.');
}

function rejectRedirectedDirectory(path) {
  try {
    if (lstatSync(path).isSymbolicLink() || relative(path, realpathSync(path))) {
      throw new Error('Private artwork output cannot use a redirected directory.');
    }
  } catch (error) {
    if (error.code !== 'ENOENT') throw error;
  }
}

export function loadPrivateArtwork(root, ids) {
  if (!lstatSync(root).isDirectory() || realpathSync(root) !== root) {
    throw new Error('The private artwork directory must be a real local directory.');
  }
  function readLocal(name, limit) {
    const path = join(root, name);
    const stat = lstatSync(path);
    if (!stat.isFile() || stat.size === 0 || stat.size > limit) throw new Error(`Invalid artwork file: ${name}.`);
    return readFileSync(path);
  }
  const manifest = JSON.parse(readLocal('manifest.json', 128 * 1024).toString('utf8'));
  if (manifest.version !== 1 || !Array.isArray(manifest.cards) || manifest.cards.length !== ids.length) {
    throw new Error('The private manifest must cover all 38 cards.');
  }
  const assigned = new Set();
  const digests = new Set();
  return manifest.cards.map(card => {
    if (!card || !ids.includes(card.id) || assigned.has(card.id) || card.file !== `${card.id}.png`) {
      throw new Error('Expected one canonical PNG filename per Cyberpunk card.');
    }
    if (card.verifiedOriginal !== true || [card.source, card.attribution, card.permission]
      .some(value => typeof value !== 'string' || !value.trim())) {
      throw new Error(`Original artwork, provenance, credit and personal-use permission are required for ${card.id}.`);
    }
    const bytes = readLocal(card.file, maxBytes);
    const { width, height } = pngDimensions(bytes);
    if (width !== card.width || height !== card.height) throw new Error(`Dimensions differ for ${card.id}.`);
    const sha256 = createHash('sha256').update(bytes).digest('hex');
    if (sha256 !== card.sha256) throw new Error(`SHA-256 differs for ${card.id}.`);
    if (digests.has(sha256)) throw new Error(`Duplicate artwork bytes for ${card.id}.`);
    assigned.add(card.id);
    digests.add(sha256);
    return { id: card.id, bytes, attribution: card.attribution };
  });
}

export function cyberpunkArtwork({ enabled, ci, command }) {
  if (enabled && (ci || command !== 'build')) {
    throw new Error('Private Cyberpunk artwork is supported only in an explicit local production build.');
  }
  return {
    name: 'fluffytarrot-cyberpunk-artwork',
    config: () => enabled ? { build: { outDir: privateOutput } } : undefined,
    configResolved(config) {
      const target = resolve(config.root, config.build.outDir);
      const privateTarget = resolve(project, privateOutput);
      if (enabled && relative(privateTarget, target)) {
        throw new Error(`Private artwork output must remain in private-artwork/cyberpunk-dist (resolved output: ${target}).`);
      }
      if (!enabled && !relative(privateTarget, target)) throw new Error('Public builds cannot overwrite the private artwork output.');
      if (enabled) {
        rejectRedirectedDirectory(resolve(project, 'private-artwork'));
        rejectRedirectedDirectory(privateTarget);
      }
    },
    resolveId(id) { return id === moduleId ? '\0' + id : undefined; },
    load(id) {
      if (id !== '\0' + moduleId) return;
      if (!enabled) return 'export default {};';
      const canonicalIds = JSON.parse(readFileSync(join(project, 'content/decks/heartspun_tarot.json'), 'utf8')).cardIds;
      const ids = expectedCardIds(readFileSync(join(project, 'docs/CYBERPUNK_GAME_ART_INVENTORY.csv'), 'utf8'), canonicalIds);
      const artwork = loadPrivateArtwork(resolve(project, 'private-artwork/cyberpunk'), ids);
      const entries = artwork.map(({ id, bytes, attribution }) => {
        const ref = this.emitFile({ type: 'asset', name: `cyberpunk-${id}.png`, source: bytes });
        return `${JSON.stringify(id)}:{url:import.meta.ROLLUP_FILE_URL_${ref},attribution:${JSON.stringify(attribution)}}`;
      });
      return `export default {${entries.join(',')}};`;
    }
  };
}

export function artworkPluginFor(command) {
  return cyberpunkArtwork({
    command,
    enabled: process.env.FLUFFYTARROT_PRIVATE_CYBERPUNK === '1',
    ci: Boolean(process.env.CI || process.env.GITHUB_ACTIONS),
  });
}

if (process.argv[1] && pathToFileURL(process.argv[1]).href === import.meta.url) {
  const target = process.env.CARGO_TARGET_DIR;
  if (process.env.FLUFFYTARROT_PRIVATE_CYBERPUNK !== '1' || process.env.CI || process.env.GITHUB_ACTIONS
    || !target || relative(target, resolve(project, 'private-artwork/cyberpunk-target'))) {
    throw new Error('The private build requires explicit opt-in and an isolated private Cargo target.');
  }
  rejectRedirectedDirectory(resolve(project, 'private-artwork'));
  rejectRedirectedDirectory(target);
  const build = spawnSync(process.execPath, [join(project, 'node_modules/vite/bin/vite.js'), 'build'], {
    cwd: project, stdio: 'inherit',
  });
  if (build.error) throw build.error;
  process.exitCode = build.status ?? 1;
}
