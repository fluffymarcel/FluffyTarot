export interface SpriteAtlas {
  url: string;
  columns: number;
  rows: number;
  cellWidth: number;
  cellHeight: number;
}

export interface SpriteTrack {
  row: number;
  frames: readonly { column: number; durationMs: number }[];
}

export type YumikoAnimationState = 'idle' | 'walk';

export interface YumikoStyleDefinition {
  atlas: SpriteAtlas;
  idle: SpriteTrack;
  walk?: SpriteTrack;
}

// All four v1 archive READMEs specify the same geometry.
const geometry = {
  columns: 8,
  rows: 9,
  cellWidth: 192,
  cellHeight: 208,
};

// Each style's original previews/00_idle.gif uses this same order and timing.
const idle: SpriteTrack = {
  row: 0,
  frames: [
    { column: 0, durationMs: 280 },
    { column: 1, durationMs: 110 },
    { column: 2, durationMs: 110 },
    { column: 3, durationMs: 140 },
    { column: 4, durationMs: 140 },
    { column: 5, durationMs: 320 },
  ],
};

// The archive has directional running rows and no dedicated walking sequence.
export const yumikoStyles = {
  main: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/spritesheet.webp', import.meta.url).href },
    idle,
  },
  capri: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/capri.webp', import.meta.url).href },
    idle,
  },
  misty: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/misty.webp', import.meta.url).href },
    idle,
  },
  unicorn: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/unicorn.webp', import.meta.url).href },
    idle,
  },
} satisfies Record<string, YumikoStyleDefinition>;

export type YumikoStyle = keyof typeof yumikoStyles;

export function isYumikoStyle(value: unknown): value is YumikoStyle {
  return typeof value === 'string' && Object.hasOwn(yumikoStyles, value);
}
