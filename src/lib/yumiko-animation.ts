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

// Geometry from the Main archive README. Frame order and delay from previews/00_idle.gif.
export const yumikoMainAtlas: SpriteAtlas = {
  url: new URL('../../assets/companion/yumiko/spritesheet.webp', import.meta.url).href,
  columns: 8,
  rows: 9,
  cellWidth: 192,
  cellHeight: 208,
};

export const yumikoMainIdle: SpriteTrack = {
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
