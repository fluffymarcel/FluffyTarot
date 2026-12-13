import { createHash } from 'node:crypto';
import { readFile, readdir } from 'node:fs/promises';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const assetRoot = path.join(root, 'assets', 'tarot', 'heartspun-tarot');
const sourceRoot = path.join(assetRoot, 'source');
const exportRoot = path.join(assetRoot, 'exports');

function fail(message) {
  throw new Error(`Heartspun WebP verification failed: ${message}`);
}

async function sha256(filePath) {
  return createHash('sha256').update(await readFile(filePath)).digest('hex');
}

function webpDimensions(bytes) {
  if (bytes.toString('ascii', 0, 4) !== 'RIFF' || bytes.toString('ascii', 8, 12) !== 'WEBP') return null;
  let offset = 12;
  while (offset + 8 <= bytes.length) {
    const chunk = bytes.toString('ascii', offset, offset + 4);
    const length = bytes.readUInt32LE(offset + 4);
    const dataOffset = offset + 8;
    if (dataOffset + length > bytes.length) return null;
    if (chunk === 'VP8 ' && length >= 10 && bytes[dataOffset + 3] === 0x9d && bytes[dataOffset + 4] === 0x01 && bytes[dataOffset + 5] === 0x2a) {
      return {
        width: bytes.readUInt16LE(dataOffset + 6) & 0x3fff,
        height: bytes.readUInt16LE(dataOffset + 8) & 0x3fff,
      };
    }
    offset = dataOffset + length + (length & 1);
  }
  return null;
}

const manifest = JSON.parse(await readFile(path.join(exportRoot, 'WEBP_MANIFEST.json'), 'utf8'));
const sourceManifest = await readFile(path.join(sourceRoot, 'SOURCE_SHA256SUMS.txt'), 'utf8');
const sourceRows = new Map();
for (const line of sourceManifest.split(/\r?\n/)) {
  const match = line.match(/^([0-9a-f]{64})\s+(\d+)\s+(\d+)\s+(\d+)\s+(.+)$/i);
  if (match) sourceRows.set(match[5], { sha256: match[1].toLowerCase(), bytes: Number(match[2]), width: Number(match[3]), height: Number(match[4]) });
}

const catalog = JSON.parse(await readFile(path.join(root, 'content', 'asset-catalog.json'), 'utf8'));
const cardAssets = catalog.assets.filter((asset) => asset.category === 'tarot_card_art' && asset.id.startsWith('heartspun-card-'));
const deck = JSON.parse(await readFile(path.join(root, 'content', 'decks', 'heartspun_tarot.json'), 'utf8'));
const records = JSON.parse(await readFile(path.join(root, 'content', 'knowledge', 'rider_waite_smith.json'), 'utf8'));
const cardIds = records.records.map((record) => record.cardId);
const ids = new Set(cardIds);

if (ids.size !== 78 || cardIds.length !== 78) fail(`canonical knowledge has ${ids.size} unique IDs, expected 78`);
if (manifest.schemaVersion !== 1 || manifest.deckId !== deck.id || manifest.cardCount !== 78) fail('manifest schema, deck ID, or card count is invalid');
if (sourceRows.size !== 78 || manifest.entries.length !== 78 || cardAssets.length !== 78) fail('source, manifest, or catalog does not contain exactly 78 card records');
if (deck.cardIds.length !== 78 || new Set(deck.cardIds).size !== 78) fail('deck must contain 78 unique canonical card IDs');
if (Object.keys(deck.artworkRefs).length !== 78) fail('deck must contain 78 artwork references');
if (!/1\.6\.0/.test(manifest.encoder?.version ?? '') || !/0\.4\.2/.test(manifest.encoder?.libsharpyuvVersion ?? '')) fail('encoder version differs from the pinned benchmark');

const webpFiles = (await readdir(exportRoot)).filter((name) => name.endsWith('.webp'));
if (webpFiles.length !== 78) fail(`found ${webpFiles.length} production WebP files, expected 78`);

const assetByCardId = new Map(cardAssets.map((asset) => [asset.id, asset]));
const manifestIds = new Set();
let totalBytes = 0;

for (const entry of manifest.entries) {
  const cardId = entry.cardId;
  if (!ids.has(cardId) || manifestIds.has(cardId)) fail(`unknown or duplicate card ID ${cardId}`);
  manifestIds.add(cardId);

  const sourceName = `${cardId}.jpeg`;
  const outputName = `${cardId}.webp`;
  const source = sourceRows.get(sourceName);
  const asset = assetByCardId.get(`heartspun-card-${cardId}`);
  if (!source || entry.sourceFile !== sourceName || entry.outputFile !== outputName) fail(`manifest file mapping is invalid for ${cardId}`);
  if (!asset || asset.localAssetPath !== `assets/tarot/heartspun-tarot/exports/${outputName}`) fail(`catalog mapping is invalid for ${cardId}`);
  if (!asset.productionEligible || asset.productionStatus !== 'approved' || asset.permissionStatus !== 'approved') fail(`production attribution gate is incomplete for ${cardId}`);
  if (asset.visibleCredit !== 'Credits to: Erin Haldane' || !asset.originalPublicationUrl || !asset.creatorProfileUrl) fail(`creator/source attribution is incomplete for ${cardId}`);
  if (!asset.license.proofReference?.includes('oral confirmation') || !asset.license.allowedModifications?.some((item) => item.includes('1200 px') && item.includes('WebP'))) fail(`derivative permission scope is missing for ${cardId}`);

  const sourcePath = path.join(sourceRoot, sourceName);
  const outputPath = path.join(exportRoot, outputName);
  const sourceStat = await readFile(sourcePath);
  const outputStat = await readFile(outputPath);
  const sourceHash = createHash('sha256').update(sourceStat).digest('hex');
  const outputHash = createHash('sha256').update(outputStat).digest('hex');
  if (sourceHash !== source.sha256 || sourceHash !== entry.sourceSha256) fail(`original source hash mismatch for ${cardId}`);
  if (outputHash !== entry.outputSha256 || outputStat.length !== entry.outputBytes) fail(`WebP hash or byte size mismatch for ${cardId}`);
  if (entry.sourceBytes !== source.bytes || entry.width > 1200 || entry.height > 1200 || entry.width < 1 || entry.height < 1) fail(`dimensions or source size are invalid for ${cardId}`);
  const actualDimensions = webpDimensions(outputStat);
  if (!actualDimensions || actualDimensions.width !== entry.width || actualDimensions.height !== entry.height) fail(`encoded WebP dimensions differ from manifest for ${cardId}`);
  const sourceRatio = source.width / source.height;
  const outputRatio = entry.width / entry.height;
  if (Math.abs(sourceRatio - outputRatio) > 0.002) fail(`aspect ratio changed for ${cardId}`);
  totalBytes += outputStat.length;
}

if (manifestIds.size !== 78 || totalBytes !== manifest.totalBytes) fail(`manifest total mismatch (${totalBytes} bytes)`);

const benchmarkArg = process.argv.find((argument) => argument.startsWith('--benchmark-dir='));
if (benchmarkArg) {
  const benchmarkRoot = path.resolve(benchmarkArg.slice('--benchmark-dir='.length));
  const benchmark = JSON.parse(await readFile(path.join(benchmarkRoot, 'results.json'), 'utf8'));
  if (!/1\.6\.0/.test(benchmark.encoderVersion ?? '')) fail('reproduction used a different libwebp encoder version');
  const regenerated = benchmark.results.filter((entry) => entry.longSide === 1200 && entry.quality === 84);
  if (regenerated.length !== 78) fail(`reproduction generated ${regenerated.length} Q84/1200 outputs`);
  for (const entry of regenerated) {
    const filePath = path.join(benchmarkRoot, entry.relativePath);
    const generatedHash = await sha256(filePath);
    const production = manifest.entries.find((candidate) => candidate.cardId === entry.card);
    if (!production || generatedHash !== production.outputSha256 || entry.webpBytes !== production.outputBytes) fail(`reproduced Q84/1200 bytes differ for ${entry.card}`);
  }
  console.log('Verified clean Q84/1200 conversion reproduces all 78 production WebP hashes.');
}

if (process.argv.includes('--check-dist')) {
  const distRoot = path.join(root, 'dist');
  const bundledNames = [];
  async function collectImages(directory) {
    for (const entry of await readdir(directory, { withFileTypes: true })) {
      const entryPath = path.join(directory, entry.name);
      if (entry.isDirectory()) await collectImages(entryPath);
      else if (/\.(?:webp|jpe?g)$/i.test(entry.name)) bundledNames.push(path.relative(distRoot, entryPath));
    }
  }
  await collectImages(distRoot);
  const sprites = new Set();
  for (const style of ['spritesheet', 'capri', 'misty', 'unicorn']) {
    const matches = bundledNames.filter((file) => path.basename(file).startsWith(`${style}-`) && file.endsWith('.webp'));
    const original = path.join(root, 'assets', 'companion', 'yumiko', `${style}.webp`);
    if (matches.length !== 1 || await sha256(path.join(distRoot, matches[0])) !== await sha256(original)) {
      fail(`expected one unchanged Yumiko atlas for ${style}`);
    }
    sprites.add(matches[0]);
  }
  // The Cyberpunk verifier validates its separately named exports independently.
  const cardNames = bundledNames.filter((file) => !sprites.has(file)).map((file) => path.basename(file));
  const bundledWebp = cardNames.filter((name) => name.endsWith('.webp') && !name.startsWith('cyberpunk-')).length;
  const bundledJpeg = bundledNames.filter((name) => /\.jpe?g$/i.test(name)).length;
  const rws = JSON.parse(await readFile(path.join(root, 'assets', 'tarot', 'rider-waite-smith', 'visual-deck-manifest-v1.json'), 'utf8'));
  const missingDeckMappings = rws.cards.filter((entry) => cardNames.filter((name) => name.startsWith(`${entry.cardId}-`) && name.endsWith('.webp')).length !== 2);
  if (bundledWebp !== 156 || bundledJpeg !== 10 || missingDeckMappings.length) {
    fail(`frontend output contains ${bundledWebp} WebP and ${bundledJpeg} JPEG files; expected both 78-card decks and ten wallpaper JPEGs${missingDeckMappings.length ? `; incomplete visual mappings: ${missingDeckMappings.map((entry) => entry.cardId).slice(0, 8).join(', ')}` : ''}`);
  }
  console.log('Verified Vite output contains 78 Heartspun and 78 RWS WebP card assets plus four unchanged Yumiko atlases and ten wallpaper JPEGs.');
}

console.log(`Verified 78 canonical Heartspun mappings, source hashes, WebP hashes, attribution, dimensions and ${totalBytes} output bytes.`);
