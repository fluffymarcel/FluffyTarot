import catalog from '../../assets/wallpapers/manifest.json';

export type WallpaperLocale = 'en' | 'ru' | 'uk';
export interface WallpaperEntry {
  id: string;
  title: Record<WallpaperLocale, string>;
  creator: { name: string; role: string; profileUrl: string | null };
  sourcePageUrl: string;
  originalFileUrl: string;
  originalPath: string;
  original: { sha256: string; bytes: number; width: number; height: number; format: string };
  license: { name: string; shortName: string; url: string; attributionRequired: boolean; derivativesAllowed: boolean; shareAlike: boolean; requiredCredit: string | null };
  creditType: 'required' | 'courtesy';
  runtimePath: string;
  runtime: { sha256: string; bytes: number; width: number; height: number; format: string; modified: boolean; modificationNotice: string };
  sfwReviewed: boolean;
  productionApproved: boolean;
  src: string;
}

const imageById: Record<string, string> = {
  'in-the-enchanted-forest': new URL('../../assets/wallpapers/exports/in-the-enchanted-forest.jpg', import.meta.url).href,
  'waterfall-in-forest': new URL('../../assets/wallpapers/exports/waterfall-in-forest.jpg', import.meta.url).href,
  'lavender-field-in-bloom': new URL('../../assets/wallpapers/exports/lavender-field-in-bloom.jpg', import.meta.url).href,
  'sunset-over-stony-man-mountain': new URL('../../assets/wallpapers/exports/sunset-over-stony-man-mountain.jpg', import.meta.url).href,
  'the-mountain-at-dusk': new URL('../../assets/wallpapers/exports/the-mountain-at-dusk.jpg', import.meta.url).href,
  'mountains-at-sunrise': new URL('../../assets/wallpapers/exports/mountains-at-sunrise.jpg', import.meta.url).href,
  'chisos-mountains-sunset': new URL('../../assets/wallpapers/exports/chisos-mountains-sunset.jpg', import.meta.url).href,
  'lands-run-falls': new URL('../../assets/wallpapers/exports/lands-run-falls.jpg', import.meta.url).href,
  'long-meadow': new URL('../../assets/wallpapers/exports/long-meadow.jpg', import.meta.url).href,
  'denali-sunrise': new URL('../../assets/wallpapers/exports/denali-sunrise.jpg', import.meta.url).href,
};

export const wallpaperCatalog = (catalog.wallpapers as WallpaperEntry[])
  .filter((wallpaper) => wallpaper.productionApproved && wallpaper.sfwReviewed && imageById[wallpaper.id])
  .map((wallpaper) => ({ ...wallpaper, src: imageById[wallpaper.id] }));

export function getWallpaper(id: string | null): WallpaperEntry | undefined {
  return wallpaperCatalog.find((wallpaper) => wallpaper.id === id);
}
