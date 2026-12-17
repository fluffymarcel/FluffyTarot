<script lang="ts">
  import { t } from '../i18n';
  import type { Locale, PositionInterpretation, SpreadPosition } from '../reading-types';
  import AssetAttribution from './AssetAttribution.svelte';
  import type { CardFrameId, VisualArtwork } from '../visual-assets';

  let { locale, card, position, artwork = null, showArtworkAuthors = false, visualFrame = 'classic-antique', unavailableMessage }: { locale: Locale; card: PositionInterpretation; position: SpreadPosition; artwork?: VisualArtwork | null; showArtworkAuthors?: boolean; visualFrame?: CardFrameId; unavailableMessage: string } = $props();
</script>

<article id="reading-position-{position.id}" class="card-position">
  <div class="card-topline">
    <span class="position-number">{String(card.positionIndex + 1).padStart(2, '0')}</span>
    <div><p class="position-label">{t(locale, 'position')}</p><h3>{card.positionName}</h3></div>
    <span class="orientation" class:reversed={card.orientation === 'reversed'}>
      {card.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}
    </span>
  </div>
  {#if artwork}
    <AssetAttribution asset={artwork.asset} attribution={artwork.attribution} source={artwork.source} src={artwork.url} alt={`${card.cardName} · ${card.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}`} {locale} orientation={card.orientation} showAuthor={showArtworkAuthors} artworkTitle={card.cardName} frame={artwork.frame} skin={artwork.skin} />
  {:else}
    <div class="card-face" class:cyberpunk={visualFrame === 'neon-cyberpunk'} aria-label={`${card.cardName} · ${card.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}`}>
      <span class="card-star" aria-hidden="true">✦</span>
      <strong>{card.cardName}</strong>
      <span class="card-archetype">{card.archetype}</span>
      <small class="asset-unavailable">{unavailableMessage}</small>
    </div>
  {/if}
  <div class="position-meaning">
    <p class="why-here">{t(locale, 'whyHere')}</p>
    <p>{card.contextualMeaning}</p>
    <p class="position-description">{card.questionLink || position.description[locale] || ''}</p>
  </div>
  <div class="reflection-block">
    <h4>{t(locale, 'advice')}</h4><p>{card.practicalAdvice}</p>
    <h4>{t(locale, 'reflection')}</h4><p>{card.reflection}</p>
  </div>
  <details class="card-detail">
    <summary>{t(locale, 'showDetail')}</summary>
    <h4>{t(locale, 'cardMeaning')}</h4><p>{card.meaning}</p>
    <h4>{t(locale, 'visual')}</h4><ul>{#each card.visualSymbolism as symbol}<li>{symbol}</li>{/each}</ul>
    <h4>{t(locale, 'psychology')}</h4><p>{card.psychology}</p>
    {#if card.cautions.length}<ul>{#each card.cautions as caution}<li>{caution}</li>{/each}</ul>{/if}
    <h4>{t(locale, 'knowledgeReferences')}</h4><ul>{#each card.sources as source}<li><code>{source}</code></li>{/each}</ul>
  </details>
</article>

<style>
  .card-position { display: grid; grid-template-columns: minmax(130px, 160px) minmax(0,1fr); gap: 16px 19px; padding: 18px; border: 1px solid var(--color-border-subtle); border-radius:16px; background: color-mix(in srgb,var(--color-surface-primary) 90%,var(--color-background)); }
  .card-topline { grid-column: 1 / -1; display: flex; align-items: center; gap: 12px; }
  .position-number { color: var(--color-accent-text); font: 400 27px Georgia, 'Times New Roman', serif; }
  .position-label, .why-here { margin: 0 0 5px; color: var(--color-accent-text); font-size: 9px; letter-spacing: .13em; text-transform: uppercase; }
  h3 { margin: 0; color: var(--color-text-primary); font: 400 20px/1.2 Georgia, 'Times New Roman', serif; }
  .orientation { margin-left: auto; padding: 5px 8px; border: 1px solid var(--color-border-subtle); border-radius:999px; color: var(--color-accent-text); font-size: .78rem; }
  .orientation.reversed { border-color: color-mix(in srgb,var(--color-accent-primary) 60%,var(--color-border-subtle)); background:color-mix(in srgb,var(--color-accent-primary) 8%,var(--color-surface-primary)); }
  .card-face { aspect-ratio: .72; min-height: 160px; padding: 16px 9px; border: 1px solid var(--color-accent-primary); outline: 1px solid color-mix(in srgb,var(--color-accent-primary) 25%,transparent); outline-offset: -7px; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 9px; border-radius:8px; text-align: center; background: radial-gradient(ellipse,color-mix(in srgb,var(--color-accent-primary) 16%,transparent),transparent 63%),var(--color-surface-primary); }
  .card-face strong { font: 400 18px/1.25 Georgia, 'Times New Roman', serif; }
  .card-face.cyberpunk { border: 2px solid #5cf6eb; outline-color: #e64ed099; background: radial-gradient(ellipse,#2b1d45,transparent 63%),linear-gradient(145deg,#11182d,#25203b 56%,#381a3d); box-shadow: 0 0 0 1px #e64ed066,0 0 14px #40e8df45; color:#fff; }
  .card-face.cyberpunk .card-star { color:#68f7ed; text-shadow:0 0 7px #68f7ed; }
  .card-star { color: var(--color-accent-text); font-size: 21px; }
  .card-archetype { color: var(--color-text-muted); font: italic 12px/1.4 Georgia, 'Times New Roman', serif; }
  .asset-unavailable { max-width: 20ch; color: var(--color-text-muted); font: .78rem/1.4 Inter,'Segoe UI',system-ui,sans-serif; }
  .position-meaning, .reflection-block { align-self: center; }
  .position-meaning p, .reflection-block p, .card-detail p, .card-detail li { color: var(--color-text-primary); font: 1rem/1.7 Inter, 'Segoe UI', system-ui, sans-serif; }
  .position-meaning > p:not(.why-here) { margin: 0 0 10px; }
  .position-meaning > p:first-of-type:not(.why-here) { font-size: 15px; color: var(--color-text-primary); }
  .position-description { color: var(--color-text-muted) !important; }
  .reflection-block { grid-column: 2; width: 100%; padding-top: 8px; border-top: 1px solid var(--color-border-subtle); }
  .reflection-block h4, .card-detail h4 { margin: 10px 0 3px; color: var(--color-accent-text); font-size: 9px; letter-spacing: .12em; text-transform: uppercase; }
  .reflection-block p { margin: 0 0 9px; }
  .card-detail { grid-column: 1 / -1; border-top: 1px solid var(--color-border-subtle); padding-top: 10px; }
  .card-detail summary { color: var(--color-text-muted); font-size: 11px; cursor: pointer; }
  .card-detail ul { margin: 5px 0 10px; }
  .card-detail code { color: var(--color-text-muted); font-size: 10px; }
  @media (max-width: 540px) { .card-position { grid-template-columns: 1fr; } .card-topline,.card-detail,.reflection-block { grid-column: 1; } .card-face { max-width: 160px; width: 100%; margin: auto; } }
</style>
