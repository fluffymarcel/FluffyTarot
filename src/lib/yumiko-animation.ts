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

export function spriteTrackDuration(track: SpriteTrack): number {
  return track.frames.reduce((total, frame) => total + frame.durationMs, 0);
}

export type YumikoReaction = 'jump' | 'waving' | 'failed' | 'review';
export type YumikoAnimationState = 'idle' | 'walk' | 'running' | 'waiting' | 'working' | YumikoReaction;
export type YumikoDirection = 'left' | 'right';

export interface YumikoStyleDefinition {
  atlas: SpriteAtlas;
  idle: SpriteTrack;
  walk?: SpriteTrack;
  running?: Partial<Record<YumikoDirection, SpriteTrack>>;
  jump?: SpriteTrack;
  waving: SpriteTrack;
  failed: SpriteTrack;
  waiting: SpriteTrack;
  working: SpriteTrack;
  review: SpriteTrack;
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

// All four v1 running previews use eight columns in order with these delays.
const runningFrames = [120, 120, 120, 120, 120, 120, 120, 220].map((durationMs, column) => ({ column, durationMs }));
const running: Record<YumikoDirection, SpriteTrack> = {
  right: { row: 1, frames: runningFrames },
  left: { row: 2, frames: runningFrames },
};

// The original v1 waving previews use row 3 for all four styles.
const waving: SpriteTrack = {
  row: 3,
  frames: [140, 140, 140, 280].map((durationMs, column) => ({ column, durationMs })),
};

// The original v1 jumping previews use row 4. Keep all five cells, including Misty's repeated pose.
const jump: SpriteTrack = {
  row: 4,
  frames: [140, 140, 140, 140, 280].map((durationMs, column) => ({ column, durationMs })),
};

// The original v1 failed previews use row 5. Keep Misty's repeated closing pose.
const failed: SpriteTrack = {
  row: 5,
  frames: [140, 140, 140, 140, 140, 140, 140, 240].map((durationMs, column) => ({ column, durationMs })),
};

// The original v1 waiting previews use row 6. Keep Misty's repeated closing pose.
const waiting: SpriteTrack = {
  row: 6,
  frames: [150, 150, 150, 150, 150, 260].map((durationMs, column) => ({ column, durationMs })),
};

// The original v1 previews name row 7 "running" for the stationary working loop.
const working: SpriteTrack = {
  row: 7,
  frames: [120, 120, 120, 120, 120, 220].map((durationMs, column) => ({ column, durationMs })),
};

// The original v1 review previews use row 8. Keep Misty's repeated closing pose.
const review: SpriteTrack = {
  row: 8,
  frames: [150, 150, 150, 150, 150, 280].map((durationMs, column) => ({ column, durationMs })),
};

// The archive has no dedicated walking sequence.
export const yumikoStyles = {
  main: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/spritesheet.webp', import.meta.url).href },
    idle,
    running,
    jump,
    waving,
    failed,
    waiting,
    working,
    review,
  },
  capri: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/capri.webp', import.meta.url).href },
    idle,
    running,
    jump,
    waving,
    failed,
    waiting,
    working,
    review,
  },
  misty: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/misty.webp', import.meta.url).href },
    idle,
    running,
    jump,
    waving,
    failed,
    waiting,
    working,
    review,
  },
  unicorn: {
    atlas: { ...geometry, url: new URL('../../assets/companion/yumiko/unicorn.webp', import.meta.url).href },
    idle,
    running,
    jump,
    waving,
    failed,
    waiting,
    working,
    review,
  },
} satisfies Record<string, YumikoStyleDefinition>;

export type YumikoStyle = keyof typeof yumikoStyles;

export function isYumikoStyle(value: unknown): value is YumikoStyle {
  return typeof value === 'string' && Object.hasOwn(yumikoStyles, value);
}
