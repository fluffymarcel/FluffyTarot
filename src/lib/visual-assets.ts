import { CYBERPUNK_DECK, cyberpunkAttribution, cyberpunkImage, cyberpunkImageCount, cyberpunkSource } from './cyberpunk-art.svelte';
import type { CyberpunkCardSkin } from './appearance';
import { isProductionAsset, type AssetRecord } from './assets';
import type { ProductionAsset } from './assets';

interface AssetCatalog { assets: AssetRecord[] }
const catalog = Object.values(import.meta.glob<AssetCatalog>('/content/asset-catalog.json', {
  eager: true,
  import: 'default',
}))[0];
export const approvedVisualAssets: readonly ProductionAsset[] = (catalog?.assets ?? []).filter(isProductionAsset);
const approvedById = new Map(approvedVisualAssets.map(asset => [asset.id, asset]));

const heartspunUrls = import.meta.glob<string>('/assets/tarot/heartspun-tarot/exports/*.webp', {
  eager: true, query: '?url', import: 'default',
});
const rwsUrls = import.meta.glob<string>('/assets/tarot/rider-waite-smith/exports/*.webp', {
  eager: true, query: '?url', import: 'default',
});
function idFromPath(path: string): string { return path.slice(path.lastIndexOf('/') + 1, -5); }
const heartspunImageById = new Map(Object.entries(heartspunUrls).map(([path, url]) => [idFromPath(path), url]));
const rwsImageById = new Map(Object.entries(rwsUrls).map(([path, url]) => [idFromPath(path), url]));

export type VisualDeckId = 'heartspun_tarot' | 'rider_waite_smith' | typeof CYBERPUNK_DECK;
export type LegacyVisualDeckId = 'heartspun_cyberpunk';
export type CardFrameId = 'classic-antique' | 'romantic-hearts' | 'victorian-ornamental' | 'celestial' | 'neon-cyberpunk';
export interface VisualDeckIdentity { id: VisualDeckId | LegacyVisualDeckId; version: number }
export interface VisualDeckDefinition {
  id: VisualDeckId;
  version: number;
  nameKey: string;
  descriptionKey: string;
  available: boolean;
  cardCount: number;
  previewCardIds: readonly [string, string, string];
  cardToAssetId: Readonly<Record<string, string>>;
}

function assetMap(prefix: string, images: ReadonlyMap<string, string>): Record<string, string> {
  return Object.fromEntries([...images.keys()].map((cardId) => [cardId, `${prefix}${cardId}`]));
}
const heartspunMap = assetMap('heartspun-card-', heartspunImageById);
const rwsMap = assetMap('rws-1909-card-', rwsImageById);
const previews = ['major-00-the-fool', 'minor-wands-queen', 'minor-cups-ace'] as const;

export const visualDeckRegistry: readonly VisualDeckDefinition[] = [
  {
    id: 'heartspun_tarot', version: 1, nameKey: 'heartspun', descriptionKey: 'heartspunDescription',
    available: Object.keys(heartspunMap).length === 78, cardCount: 78, previewCardIds: previews, cardToAssetId: heartspunMap,
  },
  {
    id: 'rider_waite_smith', version: 1, nameKey: 'classicRwsStyle', descriptionKey: 'classicRwsDescription',
    available: Object.keys(rwsMap).length === 78, cardCount: 78, previewCardIds: previews, cardToAssetId: rwsMap,
  },
  {
    id: CYBERPUNK_DECK, version: 1, nameKey: 'cyberpunkDeck', descriptionKey: 'cyberpunkDeckDetails',
    available: cyberpunkImageCount() === 38,
    cardCount: 38, previewCardIds: ['major-00-the-fool', 'minor-wands-queen', 'minor-cups-king'], cardToAssetId: {},
  },
];

export const cardFrames: readonly { id: CardFrameId; nameKey: string; descriptionKey: string }[] = [
  { id: 'classic-antique', nameKey: 'classicAntiqueFrame', descriptionKey: 'classicAntiqueFrameDescription' },
  { id: 'romantic-hearts', nameKey: 'romanticHeartsFrame', descriptionKey: 'romanticHeartsFrameDescription' },
  { id: 'victorian-ornamental', nameKey: 'victorianFrame', descriptionKey: 'victorianFrameDescription' },
  { id: 'celestial', nameKey: 'celestialFrame', descriptionKey: 'celestialFrameDescription' },
  { id: 'neon-cyberpunk', nameKey: 'cyberpunkFrame', descriptionKey: 'cyberpunkFrameDescription' },
];

export function visualDeckById(id: string): VisualDeckDefinition | undefined {
  return visualDeckRegistry.find((deck) => deck.id === id);
}

export function availableVisualDeck(id: string, version?: number, historical = false): VisualDeckDefinition | undefined {
  if (id === 'heartspun_cyberpunk') id = 'heartspun_tarot'; // Keep old saved reading IDs renderable.
  const deck = visualDeckById(id);
  return deck && (deck.available || (historical && deck.id === CYBERPUNK_DECK))
    && (version === undefined || version === deck.version) ? deck : undefined;
}

export interface VisualArtwork {
  asset: AssetRecord | null;
  url: string;
  frame: CardFrameId;
  skin?: CyberpunkCardSkin | null;
  attribution?: string;
  source?: string;
}

export function artworkForCard(
  visualDeck: VisualDeckIdentity | null | undefined,
  cardId: string,
  frame: CardFrameId = visualDeck?.id === 'heartspun_cyberpunk' ? 'neon-cyberpunk' : 'classic-antique',
  skin: CyberpunkCardSkin | null = null,
): VisualArtwork | null {
  const deck = visualDeck
    ? availableVisualDeck(visualDeck.id, visualDeck.version, true)
    : availableVisualDeck('heartspun_tarot', 1);
  if (!deck) return null;
  if (deck.id === CYBERPUNK_DECK) {
    const url = cyberpunkImage(cardId);
    return url ? { asset: null, url, frame, skin, attribution: cyberpunkAttribution(cardId), source: cyberpunkSource(cardId) } : null;
  }
  const assetId = deck.cardToAssetId[cardId];
  if (!assetId) return null;
  const asset = approvedById.get(assetId);
  const url = (deck.id === 'rider_waite_smith' ? rwsImageById : heartspunImageById).get(cardId);
  if (!asset || !url || !isProductionAsset(asset)) return null;
  return { asset, url, frame };
}
