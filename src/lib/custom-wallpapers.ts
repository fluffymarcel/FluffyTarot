export interface CustomWallpaper {
  id: string;
  title: string;
  creator: string;
  sourceUrl: string;
  type: 'image/png' | 'image/jpeg' | 'image/webp';
  blob: Blob;
}

const DATABASE = 'fluffytarrot-custom-wallpapers';
const STORE = 'images';
const MAX_BYTES = 12 * 1024 * 1024;
const objectUrls = new Map<string, string>();

function openDatabase(): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = indexedDB.open(DATABASE, 1);
    request.onupgradeneeded = () => request.result.createObjectStore(STORE, { keyPath: 'id' });
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error('Could not open wallpaper storage.'));
  });
}

function requestResult<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(request.error ?? new Error('Wallpaper storage operation failed.'));
  });
}

export async function listCustomWallpapers(): Promise<Omit<CustomWallpaper, 'blob'>[]> {
  const db = await openDatabase();
  const rows = await requestResult<CustomWallpaper[]>(db.transaction(STORE, 'readonly').objectStore(STORE).getAll());
  db.close();
  return rows.map(({ blob: _blob, ...metadata }) => metadata);
}

export async function loadCustomWallpaperUrl(id: string): Promise<string | null> {
  const existing = objectUrls.get(id);
  if (existing) return existing;
  const db = await openDatabase();
  const row = await requestResult<CustomWallpaper | undefined>(db.transaction(STORE, 'readonly').objectStore(STORE).get(id));
  db.close();
  if (!row) return null;
  const url = URL.createObjectURL(row.blob);
  objectUrls.set(id, url);
  return url;
}

export async function importCustomWallpaper(file: File, creator: string, sourceUrl: string): Promise<Omit<CustomWallpaper, 'blob'>> {
  if (file.size <= 0 || file.size > MAX_BYTES) throw new Error('size');
  if (!['image/png', 'image/jpeg', 'image/webp'].includes(file.type)) throw new Error('type');
  const signature = new Uint8Array(await file.slice(0, 12).arrayBuffer());
  const isPng = file.type === 'image/png' && signature.length >= 8 && [137, 80, 78, 71, 13, 10, 26, 10].every((byte, index) => signature[index] === byte);
  const isJpeg = file.type === 'image/jpeg' && signature[0] === 0xff && signature[1] === 0xd8 && signature[2] === 0xff;
  const isWebp = file.type === 'image/webp' && String.fromCharCode(...signature.slice(0, 4)) === 'RIFF' && String.fromCharCode(...signature.slice(8, 12)) === 'WEBP';
  if (!isPng && !isJpeg && !isWebp) throw new Error('signature');
  const bitmap = await createImageBitmap(file);
  const { width, height } = bitmap;
  bitmap.close();
  if (width < 640 || height < 360 || width > 12000 || height > 12000) throw new Error('dimensions');
  let normalizedSource = sourceUrl.trim();
  if (normalizedSource) {
    let parsed: URL;
    try { parsed = new URL(normalizedSource); } catch { throw new Error('source'); }
    if (!['http:', 'https:'].includes(parsed.protocol)) throw new Error('source');
    normalizedSource = parsed.href;
  }
  const id = `custom:${crypto.randomUUID()}`;
  const row: CustomWallpaper = { id, title: file.name.replace(/\.[^.]+$/, '').slice(0, 80) || 'Wallpaper', creator: creator.trim().slice(0, 100), sourceUrl: normalizedSource, type: file.type as CustomWallpaper['type'], blob: file.slice(0, file.size, file.type) };
  const db = await openDatabase();
  await requestResult(db.transaction(STORE, 'readwrite').objectStore(STORE).put(row));
  db.close();
  return { id: row.id, title: row.title, creator: row.creator, sourceUrl: row.sourceUrl, type: row.type };
}

export async function removeCustomWallpaper(id: string): Promise<void> {
  const existing = objectUrls.get(id);
  if (existing) URL.revokeObjectURL(existing);
  objectUrls.delete(id);
  const db = await openDatabase();
  await requestResult(db.transaction(STORE, 'readwrite').objectStore(STORE).delete(id));
  db.close();
}
