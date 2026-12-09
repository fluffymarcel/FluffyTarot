export const CYBERPUNK_DECK = 'cyberpunk_2077_game' as const;
export const CYBERPUNK_SOURCE = 'https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/';
const DATABASE = 'fluffytarrot-cyberpunk-art-v1';
const STORE = 'cards';
type CardImage = { id: string; blob: Blob; digest: string; width: number; height: number };
let images = $state.raw(new Map<string, string>());
let loading: Promise<void> | undefined;

export const cyberpunkImage = (id: string): string | undefined => images.get(id);
export const cyberpunkImageCount = (): number => images.size;

function open(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: 'id' });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function records(db: IDBDatabase): Promise<CardImage[]> {
  return new Promise((resolve, reject) => {
    const request = db.transaction(STORE).objectStore(STORE).getAll();
    request.onsuccess = () => resolve(request.result as CardImage[]);
    request.onerror = () => reject(request.error);
  });
}

function show(rows: CardImage[]) {
  const previous = images;
  images = new Map(rows.map(({ id, blob }) => [id, URL.createObjectURL(blob)]));
  for (const url of previous.values()) URL.revokeObjectURL(url);
}

export function loadCyberpunkImages(): Promise<void> {
  loading ??= (async () => {
    const db = await open();
    try { show(await records(db)); }
    finally { db.close(); }
  })().catch((error: unknown) => { loading = undefined; throw error; });
  return loading;
}

export async function importCyberpunkImages(files: File[], validIds: ReadonlySet<string>): Promise<void> {
  await loadCyberpunkImages();
  const assets = new Map<string, CardImage>();
  for (const file of files) {
    const id = file.name.replace(/\.(png|jpe?g|webp)$/i, '');
    if (assets.has(id) || !validIds.has(id)) throw new Error('card-id');
    if (!file.size || file.size > 12 * 1024 * 1024) throw new Error('image');
    const data = await file.arrayBuffer();
    const head = new Uint8Array(data, 0, Math.min(12, data.byteLength));
    const prefix = String.fromCharCode(...head);
    const mime = prefix.startsWith('\x89PNG\r\n\x1a\n') ? 'image/png'
      : prefix.startsWith('\xff\xd8\xff') ? 'image/jpeg'
      : prefix.startsWith('RIFF') && prefix.slice(8) === 'WEBP' ? 'image/webp'
      : null;
    if (!mime) throw new Error('image');
    const blob = new Blob([data], { type: mime });
    const bitmap = await createImageBitmap(blob);
    const { width, height } = bitmap;
    bitmap.close();
    if (width < 100 || height < 100 || width * height > 24_000_000) throw new Error('image');
    const digest = Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256', data)), b => b.toString(16).padStart(2, '0')).join('');
    assets.set(id, { id, blob, width, height, digest });
  }
  const db = await open();
  try {
    // Check and store within one write transaction so two windows cannot insert duplicates.
    await new Promise<void>((resolve, reject) => {
      const tx = db.transaction(STORE, 'readwrite');
      const store = tx.objectStore(STORE);
      let duplicate = false;
      tx.oncomplete = () => resolve();
      tx.onabort = () => reject(duplicate ? new Error('duplicate') : tx.error);
      const request = store.getAll();
      request.onsuccess = () => {
        const combined = new Map((request.result as CardImage[]).map((row) => [row.id, row]));
        for (const [id, row] of assets) combined.set(id, row);
        duplicate = new Set([...combined.values()].map((row) => row.digest)).size !== combined.size;
        if (duplicate) { tx.abort(); return; }
        for (const row of assets.values()) store.put(row);
      };
    });
    show(await records(db));
  } finally { db.close(); }
}

export function isCyberpunkCard(id: string): boolean {
  return id.startsWith('major-') || /^minor-(wands|cups|swords|pentacles)-(page|knight|queen|king)$/.test(id);
}
