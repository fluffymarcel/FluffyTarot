import { isYumikoStyle, type YumikoStyle } from './yumiko-animation';

export type ThemeId = 'lavender-sky' | 'moonlit-ink' | 'rose-quartz' | 'forest-oracle' | 'high-contrast' | 'cyberpunk-neon' | 'cyberpunk-2077' | 'custom';
export const illustratedOrnamentStyles = ['paw-trails', 'paws-and-hearts', 'kitten-garden', 'unicorn-dreams', 'pastel-magic'] as const;
export type IllustratedOrnamentStyle = (typeof illustratedOrnamentStyles)[number];
export type OrnamentStyle = 'floral' | 'celestial' | 'lightning' | 'neon' | 'minimal' | IllustratedOrnamentStyle;

export function isIllustratedOrnament(style: OrnamentStyle): style is IllustratedOrnamentStyle {
  return illustratedOrnamentStyles.some((id) => id === style);
}
export type CyberpunkCardSkin = 'original' | 'night-city-neon';
export type ColorScheme = 'light' | 'dark';
export type AppearanceMode = 'system' | ColorScheme;
export interface CustomPalette { background: string; surface: string; accent: string }
export interface AppearancePreferences {
  appearanceMode: AppearanceMode;
  theme: ThemeId;
  custom: CustomPalette;
  ornamentStyle: OrnamentStyle;
  cyberpunkCardSkin: CyberpunkCardSkin | null;
  ornamentIntensity: number;
  ornamentScale: number;
  showOrnaments: boolean;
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
export const ORNAMENT_SCALE_RANGE = { min: 50, max: 200 } as const;
export const DEFAULT_APPEARANCE: AppearancePreferences = {
  appearanceMode: 'system',
  theme: 'lavender-sky',
  custom: { background: '#eeebf8', surface: '#ffffff', accent: '#7489d8' },
  ornamentStyle: 'floral',
  cyberpunkCardSkin: null,
  ornamentIntensity: 0.48,
  ornamentScale: 100,
  showOrnaments: true,
  showArtworkAuthors: false,
  showYumikoIdentity: true,
  wallpaperId: null,
  wallpaperOpacity: 0.28,
  wallpaperOverlay: 0.72,
  wallpaperBlur: 0,
  wallpaperFit: 'cover',
  wallpaperPosition: 'center',
  showMascot: true,
  yumikoStyle: 'main',
};

interface Palette extends CustomPalette {
  ink: string;
  muted: string;
  line: string;
  danger: string;
}

const themes: Record<Exclude<ThemeId, 'custom'>, Palette> = {
  'lavender-sky': { background: '#eeebf8', surface: '#ffffff', accent: '#596fc1', ink: '#27243a', muted: '#5c5870', line: '#d6d1e4', danger: '#a12d46' },
  'moonlit-ink': { background: '#171c2b', surface: '#222a3c', accent: '#a8c4f2', ink: '#f0f3fa', muted: '#c0c9dc', line: '#48566e', danger: '#ff9ba8' },
  'rose-quartz': { background: '#f5e9ed', surface: '#fffafc', accent: '#a84f75', ink: '#382733', muted: '#685360', line: '#e4cbd6', danger: '#9e283b' },
  'forest-oracle': { background: '#e9eee7', surface: '#f9fbf7', accent: '#3b795e', ink: '#20352d', muted: '#526a5c', line: '#cbd8cd', danger: '#9c3033' },
  'cyberpunk-neon': { background: '#10080e', surface: '#20121d', accent: '#ff003c', ink: '#eeeaf0', muted: '#bfb2c0', line: '#9b6885', danger: '#ff829e' },
  'cyberpunk-2077': { background: '#080206', surface: '#170d16', accent: '#ff003c', ink: '#d3d3d3', muted: '#c6aeb9', line: '#8d4a60', danger: '#ff6b8d' },
  'high-contrast': { background: '#000000', surface: '#111111', accent: '#ffe600', ink: '#ffffff', muted: '#f1f1f1', line: '#ffffff', danger: '#ff8080' },
};

interface PaletteVariant {
  secondaryAccent: Record<ColorScheme, string>;
  decorativeAccent?: '--neon-secondary';
  alternate: { scheme: ColorScheme; palette: Palette };
}

// Each registered preset keeps its original palette in one scheme. The other is authored here.
// Neon mode data is used when the existing worktree preset is registered.
const variants: Partial<Record<string, PaletteVariant>> = {
  'cyberpunk-2077': {
    secondaryAccent: { light: '#005d71', dark: '#72eaf8' },
    alternate: { scheme: 'light', palette: { background: '#f2e3e9', surface: '#fcf5f8', accent: '#a90029', ink: '#261019', muted: '#613746', line: '#8e5063', danger: '#981032' } },
  },
  'lavender-sky': {
    secondaryAccent: { light: '#704183', dark: '#dfadf2' },
    alternate: { scheme: 'dark', palette: { background: '#201a32', surface: '#302746', accent: '#aabaff', ink: '#f7f2ff', muted: '#d4c8ea', line: '#65577f', danger: '#ff9fb9' } },
  },
  'moonlit-ink': {
    secondaryAccent: { light: '#59558b', dark: '#c0b9f3' },
    alternate: { scheme: 'light', palette: { background: '#dde7f4', surface: '#f3f7fc', accent: '#345f9c', ink: '#172339', muted: '#465971', line: '#9aaec8', danger: '#9e3045' } },
  },
  'rose-quartz': {
    secondaryAccent: { light: '#823e57', dark: '#f0baa5' },
    alternate: { scheme: 'dark', palette: { background: '#2d1c27', surface: '#432a3b', accent: '#f0a4c6', ink: '#fff1f7', muted: '#e2becf', line: '#82536d', danger: '#ff9a9b' } },
  },
  'forest-oracle': {
    secondaryAccent: { light: '#715420', dark: '#e0c27f' },
    alternate: { scheme: 'dark', palette: { background: '#14241d', surface: '#233a2e', accent: '#91d8b4', ink: '#f1f8ed', muted: '#b8d5c5', line: '#587d6a', danger: '#ffa6a1' } },
  },
  'high-contrast': {
    secondaryAccent: { light: '#644800', dark: '#fff6a8' },
    alternate: { scheme: 'light', palette: { background: '#ffffff', surface: '#ffffff', accent: '#ffe600', ink: '#000000', muted: '#212121', line: '#000000', danger: '#9b0019' } },
  },
  'cyberpunk-neon': {
    secondaryAccent: { light: '#982676', dark: '#f383d7' },
    decorativeAccent: '--neon-secondary',
    alternate: { scheme: 'light', palette: { background: '#dbe5eb', surface: '#f1f7fa', accent: '#006c79', ink: '#1b2330', muted: '#435365', line: '#788695', danger: '#a02257' } },
  },
};

function validHex(value: unknown): value is string { return typeof value === 'string' && /^#[\da-f]{6}$/i.test(value); }
function clamp(value: number): number { return Math.min(1, Math.max(0, value)); }

export function isAppearanceMode(value: unknown): value is AppearanceMode {
  return value === 'system' || value === 'light' || value === 'dark';
}

// The 2077 preset opens in its dark palette; the mode remains independently editable.
export function appearanceThemePatch(theme: ThemeId): Partial<AppearancePreferences> {
  return theme === 'cyberpunk-2077' ? { theme, appearanceMode: 'dark' } : { theme };
}

export function resolveAppearanceMode(mode: AppearanceMode, systemScheme: ColorScheme): ColorScheme {
  return mode === 'system' ? systemScheme : mode;
}

export function loadAppearance(storage?: Storage): AppearancePreferences {
  try {
    const preferences = storage ?? window.localStorage;
    const parsed: unknown = JSON.parse(preferences.getItem(APPEARANCE_STORAGE_KEY) ?? 'null');
    if (!parsed || typeof parsed !== 'object' || Array.isArray(parsed)) return structuredClone(DEFAULT_APPEARANCE);
    const value = parsed as Partial<AppearancePreferences> & { schemaVersion?: number };
    // The old format never distinguished its default false from an explicit opt-out.
    if (value.schemaVersion === undefined || value.schemaVersion === 1) {
      value.showMascot = true;
      value.schemaVersion = 2;
      try { preferences.setItem(APPEARANCE_STORAGE_KEY, JSON.stringify(value)); } catch { /* Apply in memory. */ }
    }
    return {
      appearanceMode: isAppearanceMode(value.appearanceMode) ? value.appearanceMode : DEFAULT_APPEARANCE.appearanceMode,
      theme: value.theme && (value.theme === 'custom' || Object.hasOwn(themes, value.theme)) ? value.theme : DEFAULT_APPEARANCE.theme,
      custom: value.custom && validHex(value.custom.background) && validHex(value.custom.surface) && validHex(value.custom.accent) ? value.custom : structuredClone(DEFAULT_APPEARANCE.custom),
      ornamentStyle: value.ornamentStyle && (['floral', 'celestial', 'lightning', 'neon', 'minimal'].includes(value.ornamentStyle) || isIllustratedOrnament(value.ornamentStyle)) ? value.ornamentStyle : DEFAULT_APPEARANCE.ornamentStyle,
      cyberpunkCardSkin: value.cyberpunkCardSkin === 'original' || value.cyberpunkCardSkin === 'night-city-neon' ? value.cyberpunkCardSkin : null,
      ornamentIntensity: typeof value.ornamentIntensity === 'number' && Number.isFinite(value.ornamentIntensity) ? clamp(value.ornamentIntensity) : DEFAULT_APPEARANCE.ornamentIntensity,
      ornamentScale: typeof value.ornamentScale === 'number' && Number.isFinite(value.ornamentScale)
        ? Math.round(Math.min(ORNAMENT_SCALE_RANGE.max, Math.max(ORNAMENT_SCALE_RANGE.min, value.ornamentScale)))
        : DEFAULT_APPEARANCE.ornamentScale,
      showOrnaments: value.showOrnaments !== false,
      showArtworkAuthors: value.showArtworkAuthors === true,
      showYumikoIdentity: value.showYumikoIdentity !== false,
      wallpaperId: typeof value.wallpaperId === 'string' ? value.wallpaperId : null,
      wallpaperOpacity: typeof value.wallpaperOpacity === 'number' ? clamp(value.wallpaperOpacity) : DEFAULT_APPEARANCE.wallpaperOpacity,
      wallpaperOverlay: typeof value.wallpaperOverlay === 'number' ? clamp(value.wallpaperOverlay) : DEFAULT_APPEARANCE.wallpaperOverlay,
      wallpaperBlur: typeof value.wallpaperBlur === 'number' ? Math.min(12, Math.max(0, value.wallpaperBlur)) : DEFAULT_APPEARANCE.wallpaperBlur,
      wallpaperFit: value.wallpaperFit === 'contain' ? 'contain' : 'cover',
      wallpaperPosition: value.wallpaperPosition && ['center', 'top', 'bottom', 'left', 'right'].includes(value.wallpaperPosition) ? value.wallpaperPosition : DEFAULT_APPEARANCE.wallpaperPosition,
      showMascot: value.showMascot !== false,
      yumikoStyle: isYumikoStyle(value.yumikoStyle) ? value.yumikoStyle : DEFAULT_APPEARANCE.yumikoStyle,
    };
  } catch { return structuredClone(DEFAULT_APPEARANCE); }
}

export function saveAppearance(storage: Storage, appearance: AppearancePreferences): void {
  storage.setItem(APPEARANCE_STORAGE_KEY, JSON.stringify({ ...appearance, schemaVersion: 2 }));
}

function luminance(hex: string): number {
  const values = hex.slice(1).match(/.{2}/g)!.map((part) => parseInt(part, 16) / 255).map((v) => v <= .04045 ? v / 12.92 : ((v + .055) / 1.055) ** 2.4);
  return .2126 * values[0] + .7152 * values[1] + .0722 * values[2];
}

function contrast(a: string, b: string): number {
  const levels = [luminance(a), luminance(b)].sort((left, right) => right - left);
  return (levels[0] + .05) / (levels[1] + .05);
}

function mix(hex: string, target: string, amount: number): string {
  const channels = [1, 3, 5].map((offset) => {
    const from = parseInt(hex.slice(offset, offset + 2), 16);
    const to = parseInt(target.slice(offset, offset + 2), 16);
    return Math.round(from + (to - from) * amount).toString(16).padStart(2, '0');
  });
  return `#${channels.join('')}`;
}

function tintUntil(color: string, target: string, accepts: (hex: string) => boolean): string {
  for (let step = 0; step < 16; step++) {
    const candidate = mix(color, target, step / 16);
    if (accepts(candidate)) return candidate;
  }
  return target;
}

function customVariant(custom: CustomPalette, scheme: ColorScheme): Palette {
  const dark = scheme === 'dark';
  const modeSurface = (hex: string) => tintUntil(hex, dark ? '#14121b' : '#ffffff',
    (candidate) => dark ? luminance(candidate) <= .055 : luminance(candidate) >= .72);
  return {
    background: modeSurface(custom.background),
    surface: modeSurface(custom.surface),
    accent: custom.accent,
    ink: dark ? '#ffffff' : '#211d2d',
    muted: dark ? '#d5cee2' : '#5c536b',
    line: dark ? '#5b5668' : '#b5aec5',
    danger: dark ? '#ffa5b7' : '#a12d46',
  };
}

export function appearanceStyle(theme: ThemeId, scheme: ColorScheme, custom: CustomPalette): string {
  const variant = Object.hasOwn(variants, theme) ? variants[theme] : undefined;
  const dark = scheme === 'dark';
  const palette = theme === 'custom' ? customVariant(custom, scheme)
    : variant?.alternate.scheme === scheme ? variant.alternate.palette
    : Object.hasOwn(themes, theme) ? themes[theme]
    : dark ? variants['lavender-sky']!.alternate.palette : themes['lavender-sky'];
  const darkNeon = theme === 'cyberpunk-neon' && dark;
  const nightCity = theme === 'cyberpunk-2077' && dark;
  const highContrast = theme === 'high-contrast';
  const { background, surface, accent, ink, muted, line, danger } = palette;
  const secondary = mix(surface, background, .35);
  const elevated = mix(surface, '#ffffff', dark && !highContrast ? .05 : 0);
  const recessed = mix(secondary, dark ? '#000000' : '#777086', highContrast ? 0 : .065);
  const hover = mix(surface, accent, .08);
  const active = mix(surface, accent, .12);
  const surfaces = [background, surface, secondary, elevated, recessed, hover, active];
  const readable = (color: string, minimum: number) => tintUntil(color, dark ? '#ffffff' : '#000000',
    (candidate) => surfaces.every((base) => contrast(base, candidate) >= minimum));
  const focus = readable(accent, 3);
  const accentInk = darkNeon ? '#070409'
    : contrast(accent, '#000000') >= contrast(accent, '#ffffff') ? '#000000' : '#ffffff';
  const secondaryAccent = variant?.secondaryAccent[scheme] ?? mix(accent, muted, .35);
  return [
    `color-scheme:${scheme}`,
    `--color-background:${background}`,
    `--color-surface-primary:${surface}`,
    `--color-surface-secondary:${secondary}`,
    `--color-surface-elevated:${elevated}`,
    `--color-surface-recessed:${recessed}`,
    `--color-text-primary:${readable(ink, 4.5)}`,
    `--color-text-secondary:${readable(muted, 4.5)}`,
    `--color-text-inverse:${accentInk}`,
    `--color-accent-primary:${accent}`,
    `--color-accent-secondary:${readable(secondaryAccent, 4.5)}`,
    `--color-accent-text:${readable(darkNeon || nightCity ? '#72eaf8' : accent, 4.5)}`,
    `--color-border-subtle:${line}`,
    `--color-control-border:${readable(line, 3)}`,
    `--color-state-hover:${hover}`,
    `--color-state-active:${active}`,
    `--color-state-focus:${focus}`,
    `--color-status-success:${readable(nightCity ? '#47d58b' : dark ? '#8cdbaf' : '#24674d', 4.5)}`,
    `--color-status-warning:${readable(nightCity ? '#f3e600' : dark ? '#f1ca75' : '#76500f', 4.5)}`,
    `--color-status-error:${readable(danger, 4.5)}`,
    `--color-status-info:${readable(nightCity ? '#72eaf8' : dark ? '#abd2ff' : '#2c5f94', 4.5)}`,
    ...(variant?.decorativeAccent ? [`${variant.decorativeAccent}:${secondaryAccent}`] : []),
  ].join(';');
}
