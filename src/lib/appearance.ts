import { isYumikoStyle, type YumikoStyle } from './yumiko-animation';

export type ThemeId = 'lavender-sky' | 'moonlit-ink' | 'rose-quartz' | 'forest-oracle' | 'high-contrast' | 'custom';
export type OrnamentStyle = 'floral' | 'celestial' | 'lightning' | 'neon' | 'minimal';
export type ColorScheme = 'light' | 'dark';
export type AppearanceMode = 'system' | ColorScheme;
export interface CustomPalette { background: string; surface: string; accent: string }
export interface AppearancePreferences {
  appearanceMode: AppearanceMode;
  theme: ThemeId;
  custom: CustomPalette;
  ornamentStyle: OrnamentStyle;
  ornamentIntensity: number;
  showArtworkAuthors: boolean;
  showYumikoIdentity: boolean;
  wallpaperId: string | null;
  wallpaperOpacity: number;
  wallpaperOverlay: number;
  wallpaperBlur: number;
  wallpaperFit: 'cover' | 'contain';
  wallpaperPosition: 'center' | 'top' | 'bottom' | 'left' | 'right';
  showMascot: boolean;
  yumikoStyle: YumikoStyle;
}

export const APPEARANCE_STORAGE_KEY = 'fluffytarrot.appearance.v1';
export const DEFAULT_APPEARANCE: AppearancePreferences = {
  appearanceMode: 'system',
  theme: 'lavender-sky',
  custom: { background: '#eeebf8', surface: '#ffffff', accent: '#7489d8' },
  ornamentStyle: 'floral',
  ornamentIntensity: 0.48,
  showArtworkAuthors: false,
  showYumikoIdentity: true,
  wallpaperId: null,
  wallpaperOpacity: 0.28,
  wallpaperOverlay: 0.72,
  wallpaperBlur: 0,
  wallpaperFit: 'cover',
  wallpaperPosition: 'center',
  showMascot: false,
  yumikoStyle: 'main',
};

const themes: Record<Exclude<ThemeId, 'custom'>, { background: string; surface: string; accent: string; ink: string; muted: string; line: string; danger: string }> = {
  'lavender-sky': { background: '#eeebf8', surface: '#ffffff', accent: '#596fc1', ink: '#27243a', muted: '#5c5870', line: '#d6d1e4', danger: '#a12d46' },
  'moonlit-ink': { background: '#171c2b', surface: '#222a3c', accent: '#a8c4f2', ink: '#f0f3fa', muted: '#c0c9dc', line: '#48566e', danger: '#ff9ba8' },
  'rose-quartz': { background: '#f5e9ed', surface: '#fffafc', accent: '#a84f75', ink: '#382733', muted: '#685360', line: '#e4cbd6', danger: '#9e283b' },
  'forest-oracle': { background: '#e9eee7', surface: '#f9fbf7', accent: '#3b795e', ink: '#20352d', muted: '#526a5c', line: '#cbd8cd', danger: '#9c3033' },
  'high-contrast': { background: '#000000', surface: '#111111', accent: '#ffe600', ink: '#ffffff', muted: '#f1f1f1', line: '#ffffff', danger: '#ff8080' },
};

function validHex(value: unknown): value is string { return typeof value === 'string' && /^#[\da-f]{6}$/i.test(value); }
function clamp(value: number): number { return Math.min(1, Math.max(0, value)); }

export function isAppearanceMode(value: unknown): value is AppearanceMode {
  return value === 'system' || value === 'light' || value === 'dark';
}

export function resolveAppearanceMode(mode: AppearanceMode, systemScheme: ColorScheme): ColorScheme {
  return mode === 'system' ? systemScheme : mode;
}

export function resolveTheme(theme: ThemeId, scheme: ColorScheme): ThemeId {
  if (theme === 'lavender-sky' || theme === 'moonlit-ink') {
    return scheme === 'dark' ? 'moonlit-ink' : 'lavender-sky';
  }
  return theme;
}

export function loadAppearance(storage?: Storage): AppearancePreferences {
  try {
    const parsed: unknown = JSON.parse((storage ?? window.localStorage).getItem(APPEARANCE_STORAGE_KEY) ?? 'null');
    if (!parsed || typeof parsed !== 'object') return structuredClone(DEFAULT_APPEARANCE);
    const value = parsed as Partial<AppearancePreferences>;
    return {
      appearanceMode: isAppearanceMode(value.appearanceMode) ? value.appearanceMode : DEFAULT_APPEARANCE.appearanceMode,
      theme: value.theme && ['lavender-sky','moonlit-ink','rose-quartz','forest-oracle','high-contrast','custom'].includes(value.theme) ? value.theme : DEFAULT_APPEARANCE.theme,
      custom: value.custom && validHex(value.custom.background) && validHex(value.custom.surface) && validHex(value.custom.accent) ? value.custom : structuredClone(DEFAULT_APPEARANCE.custom),
      ornamentStyle: value.ornamentStyle && ['floral', 'celestial', 'lightning', 'neon', 'minimal'].includes(value.ornamentStyle) ? value.ornamentStyle : DEFAULT_APPEARANCE.ornamentStyle,
      ornamentIntensity: typeof value.ornamentIntensity === 'number' && Number.isFinite(value.ornamentIntensity) ? clamp(value.ornamentIntensity) : DEFAULT_APPEARANCE.ornamentIntensity,
      showArtworkAuthors: value.showArtworkAuthors === true,
      showYumikoIdentity: value.showYumikoIdentity !== false,
      wallpaperId: typeof value.wallpaperId === 'string' ? value.wallpaperId : null,
      wallpaperOpacity: typeof value.wallpaperOpacity === 'number' ? clamp(value.wallpaperOpacity) : DEFAULT_APPEARANCE.wallpaperOpacity,
      wallpaperOverlay: typeof value.wallpaperOverlay === 'number' ? clamp(value.wallpaperOverlay) : DEFAULT_APPEARANCE.wallpaperOverlay,
      wallpaperBlur: typeof value.wallpaperBlur === 'number' ? Math.min(12, Math.max(0, value.wallpaperBlur)) : DEFAULT_APPEARANCE.wallpaperBlur,
      wallpaperFit: value.wallpaperFit === 'contain' ? 'contain' : 'cover',
      wallpaperPosition: value.wallpaperPosition && ['center', 'top', 'bottom', 'left', 'right'].includes(value.wallpaperPosition) ? value.wallpaperPosition : DEFAULT_APPEARANCE.wallpaperPosition,
      showMascot: value.showMascot === true,
      yumikoStyle: isYumikoStyle(value.yumikoStyle) ? value.yumikoStyle : DEFAULT_APPEARANCE.yumikoStyle,
    };
  } catch { return structuredClone(DEFAULT_APPEARANCE); }
}

export function saveAppearance(storage: Storage, appearance: AppearancePreferences): void {
  storage.setItem(APPEARANCE_STORAGE_KEY, JSON.stringify(appearance));
}

function luminance(hex: string): number {
  const values = hex.slice(1).match(/.{2}/g)!.map((part) => parseInt(part, 16) / 255).map((v) => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  return .2126 * values[0] + .7152 * values[1] + .0722 * values[2];
}

function contrast(a: string, b: string): number {
  const levels = [luminance(a), luminance(b)].sort((left, right) => right - left);
  return (levels[0] + .05) / (levels[1] + .05);
}

export function appearanceStyle(theme: ThemeId, custom: CustomPalette): string {
  let palette: { background: string; surface: string; accent: string; ink: string; muted: string; line: string; danger: string };
  if (theme === 'custom') {
    const { background, surface, accent } = custom;
    const ink = contrast(surface, '#211d2d') >= contrast(surface, '#ffffff') ? '#211d2d' : '#ffffff';
    const muted = ink;
    palette = { background, surface, accent, ink, muted, line: luminance(surface) > .38 ? '#b5aec5' : '#5b5668', danger: '#c23852' };
  } else palette = themes[theme];
  const accentInk = contrast(palette.accent, '#171426') >= contrast(palette.accent, '#ffffff') ? '#171426' : '#ffffff';
  const accentText = contrast(palette.accent, palette.surface) >= 4.5 ? palette.accent : palette.ink;
  return [
    `--color-background:${palette.background}`,
    `--color-surface-primary:${palette.surface}`,
    `--color-text-primary:${palette.ink}`,
    `--color-text-secondary:${palette.muted}`,
    `--color-text-inverse:${accentInk}`,
    `--color-accent-primary:${palette.accent}`,
    `--color-accent-text:${accentText}`,
    `--color-border-subtle:${palette.line}`,
    `--color-status-error:${palette.danger}`,
  ].join(';');
}
