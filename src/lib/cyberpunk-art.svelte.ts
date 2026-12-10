import builtInArtwork from 'virtual:cyberpunk-artwork';

export const CYBERPUNK_DECK = 'cyberpunk_2077_game' as const;
export const CYBERPUNK_SOURCE = 'https://www.cyberpunk.net/en/news/52120/check-out-whats-coming-to-night-city-in-the-edgerunners-2-update-for-cyberpunk-2077/';
const DATABASE = 'fluffytarrot-cyberpunk-art-v1';
const STORE = 'cards';
type CardImage = { id: string; blob: Blob };
let images = $state.raw(new Map<string, string>());
let loading: Promise<void> | undefined;

export const cyberpunkImage = (id: string): string | undefined => builtInArtwork[id]?.url ?? images.get(id);
export const cyberpunkAttribution = (id: string): string | undefined => builtInArtwork[id]?.attribution;
export const cyberpunkSource = (id: string): string | undefined => builtInArtwork[id]?.source;
export const hasBuiltInCyberpunkImage = (id: string): boolean => Object.hasOwn(builtInArtwork, id);
export const cyberpunkImageCount = (): number => Object.keys(builtInArtwork).length;

function open(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error);
  });
}

async function records(db: IDBDatabase): Promise<CardImage[]> {
  return new Promise((resolve, reject) => {
    if (!db.objectStoreNames.contains(STORE)) { resolve([]); return; }
    const request = db.transaction(STORE, 'readonly').objectStore(STORE).getAll();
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
