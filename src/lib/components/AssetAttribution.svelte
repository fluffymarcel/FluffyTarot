<script lang="ts">
  import type { CyberpunkCardSkin } from '../appearance';
  import { isProductionAsset, type AssetRecord } from '../assets';
  import type { Locale, CardOrientation } from '../reading-types';
  import { t } from '../i18n';
  import { openExternalUrl } from '../external-links';
  import CardFrame from './CardFrame.svelte';
  import { CYBERPUNK_SOURCE } from '../cyberpunk-art.svelte';
  import type { CardFrameId } from '../visual-assets';

  let { asset, src, alt, locale, orientation, showAuthor = false, artworkTitle = '', attribution, source = CYBERPUNK_SOURCE, frame = 'classic-antique', skin = null }: {
    asset: AssetRecord | null;
    src: string;
    alt: string;
    locale: Locale;
    orientation: CardOrientation;
    showAuthor?: boolean;
    artworkTitle?: string;
    attribution?: string;
    source?: string;
    frame?: CardFrameId;
    skin?: CyberpunkCardSkin | null;
  } = $props();

  let productionAsset = $derived(asset && isProductionAsset(asset) ? asset : null);
  let primaryCreator = $derived.by(() => {
    if (!productionAsset) return null;
    const role = productionAsset.category.toLowerCase().includes('photo') ? 'photographer' : 'artist';
    return productionAsset.contributors.find((contributor) => contributor.role === role) ?? null;
  });
  let expanded = $state(false);
  let linkError = $state(false);

  async function follow(event: MouseEvent, url: string): Promise<void> {
    event.preventDefault();
    event.stopPropagation();
    linkError = false;
    try { await openExternalUrl(url); }
    catch { linkError = true; }
  }
</script>

{#if productionAsset || asset === null}
  <figure class="credited-asset">
    <div class="image-frame" class:reversed={orientation === 'reversed'}>
      <CardFrame {frame} {skin}><img {src} {alt} loading="lazy" decoding="async" /></CardFrame>
      {#if showAuthor && primaryCreator?.profileUrl}
        <a class="image-author" href={primaryCreator.profileUrl} onclick={(event) => void follow(event, primaryCreator.profileUrl!)}>{primaryCreator.publicName}</a>
      {:else if showAuthor && attribution}
        <span class="image-author">{attribution}</span>
      {/if}
      <button class="chevron" type="button" aria-label={expanded ? t(locale, 'hideArtworkInfo') : t(locale, 'artworkInfo')} aria-expanded={expanded} onclick={() => (expanded = !expanded)}><span aria-hidden="true">⌄</span></button>
    </div>
    {#if expanded}
      <figcaption class="details-panel">
        <p><span>{t(locale, 'illustration')}:</span> {artworkTitle || productionAsset?.title}</p>
        {#if primaryCreator}<p><span>{t(locale, 'artist')}:</span> {#if primaryCreator.profileUrl}<a href={primaryCreator.profileUrl} onclick={(event) => void follow(event, primaryCreator.profileUrl!)}>{primaryCreator.handle ?? primaryCreator.publicName}</a>{:else}{primaryCreator.handle ?? primaryCreator.publicName}{/if}</p>{/if}
        {#if productionAsset}
        <p><span>{t(locale, 'source')}:</span>{#if productionAsset.discoverySourceUrl}<a href={productionAsset.discoverySourceUrl} onclick={(event) => void follow(event, productionAsset.discoverySourceUrl!)}>{t(locale, 'officialGallery')}</a>{/if}{#if productionAsset.originalPublicationUrl}{#if productionAsset.discoverySourceUrl} · {/if}<a href={productionAsset.originalPublicationUrl} onclick={(event) => void follow(event, productionAsset.originalPublicationUrl!)}>{t(locale, 'originalPublication')}</a>{/if}</p>
        <p><span>{t(locale, 'license')}:</span>{#if productionAsset.license.url}<a href={productionAsset.license.url} onclick={(event) => void follow(event, productionAsset.license.url!)}>{productionAsset.license.name}</a>{:else}{productionAsset.license.name}{/if}</p>
        {#if productionAsset.license.allowedModifications.length}<p><span>{t(locale, 'artworkChanges')}:</span> {productionAsset.license.allowedModifications.join(' ')}</p>{/if}
        {:else}
          {#if attribution}<p>{attribution}</p>{/if}
          <a href={source} onclick={(event) => void follow(event, source)}>{t(locale, 'originalPublication')}</a>
        {/if}
      </figcaption>
    {/if}
    {#if linkError}<p class="link-error" role="status">{t(locale, 'externalLinkError')}</p>{/if}
  </figure>
{:else}
  <p class="asset-unavailable" role="status">{t(locale, 'assetUnavailable')}</p>
{/if}

<style>
  .credited-asset { margin: 0; }
  .image-frame { position: relative; isolation: isolate; }
  :global(.card-frame img) { position:relative; z-index:0; display: block; width: 100%; max-width: 100%; height: auto; border: 1px solid var(--color-border-subtle, var(--line)); }
  .image-frame.reversed :global(.card-frame img) { transform: rotate(180deg); }
  .image-author { position: absolute; inset-inline-start: .65rem; inset-block-end: .65rem; z-index: 2; max-width: calc(100% - 3.5rem); padding: .28rem .55rem; border: 1px solid rgb(255 255 255 / 32%); border-radius: 999px; background: rgb(20 16 31 / 68%); color: #fff; font: 500 .8rem/1.35 system-ui, sans-serif; text-decoration: none; backdrop-filter: blur(8px); text-shadow: 0 1px 2px #000; }
  .image-author:hover { background: rgb(20 16 31 / 86%); text-decoration: underline; text-underline-offset: .18em; }
  .chevron { position: absolute; inset-inline-end: .55rem; inset-block-end: .55rem; z-index: 3; width: 2rem; height: 2rem; display: grid; place-items: center; border: 1px solid rgb(255 255 255 / 42%); border-radius: 50%; background: rgb(20 16 31 / 70%); color: #fff; cursor: pointer; backdrop-filter: blur(8px); }
  .chevron span { display: block; font: 600 1.15rem/1 system-ui, sans-serif; transition: transform .15s ease; }
  .chevron[aria-expanded="true"] span { transform: rotate(180deg); }
  .chevron:focus-visible, a:focus-visible { outline: 2px solid var(--color-state-focus); outline-offset: 3px; }
  .details-panel { margin: 0; padding: .75rem .9rem; border: 1px solid var(--color-border-subtle); border-top: 0; border-radius: 0 0 .8rem .8rem; background: var(--color-surface-primary); color: var(--color-text-primary); font-size: .95rem; line-height: 1.5; }
  .details-panel p { margin: .15rem 0 .45rem; }
  .details-panel p:last-child { margin-bottom: .1rem; }
  .details-panel p > span { color: var(--color-text-muted); }
  .details-panel a { color: var(--color-accent-text); text-underline-offset: .15em; }
  .link-error { margin: .35rem 0 0; color: var(--color-status-error); font-size: .9rem; }
  .asset-unavailable { margin: 0; color: var(--color-text-muted); }
</style>
