<script lang="ts">
  import type { Locale } from '../reading-types';
  import type { WallpaperEntry } from '../wallpapers';
  import { t } from '../i18n';
  import ExternalLink from './ExternalLink.svelte';

  let { wallpaper, locale }: { wallpaper: WallpaperEntry; locale: Locale } = $props();
  const creatorUrl = $derived(wallpaper.creator.profileUrl?.startsWith('https://') ? wallpaper.creator.profileUrl : wallpaper.sourcePageUrl);
</script>

<details class="wallpaper-attribution">
  <summary>
    <span>{t(locale, 'artist')}: {wallpaper.license.requiredCredit ?? wallpaper.creator.name}</span>
    <span class="chevron" aria-hidden="true">⌄</span>
  </summary>
  <div class="credit-details">
    <p><strong>{t(locale, 'wallpaperArtwork')}:</strong> {wallpaper.title[locale]}</p>
    <p><strong>{t(locale, 'artist')}:</strong> <ExternalLink href={creatorUrl} {locale}>{wallpaper.creator.name}</ExternalLink></p>
    <p><strong>{t(locale, 'source')}:</strong> <ExternalLink href={wallpaper.sourcePageUrl} {locale}>{new URL(wallpaper.sourcePageUrl).hostname === 'npgallery.nps.gov' ? 'NPS Gallery' : 'Wikimedia Commons'}</ExternalLink> · <ExternalLink href={wallpaper.originalFileUrl} {locale}>{t(locale, 'wallpaperOriginalFile')}</ExternalLink></p>
    <p><strong>{t(locale, 'license')}:</strong> <ExternalLink href={wallpaper.license.url} {locale}>{wallpaper.license.name}</ExternalLink></p>
    <p><strong>{t(locale, 'wallpaperChanges')}:</strong> {wallpaper.runtime.modificationNotice}</p>
    {#if wallpaper.creditType === 'courtesy'}<p class="courtesy">{t(locale, 'courtesyCredit')}</p>{/if}
  </div>
</details>

<style>
  .wallpaper-attribution { border-top: 1px solid var(--color-border-subtle); color: var(--color-text-primary); }
  summary { display: flex; justify-content: space-between; align-items: center; gap: 12px; min-height: 42px; padding: 7px 4px; cursor: pointer; list-style: none; font-weight: 600; }
  summary::-webkit-details-marker { display: none; }
  .chevron { transition: transform .16s ease; }
  details[open] .chevron { transform: rotate(180deg); }
  .credit-details { display: grid; gap: 5px; padding: 2px 4px 12px; }
  p { margin: 0; font-size: .88rem; line-height: 1.5; overflow-wrap: anywhere; }
  .courtesy { color: var(--color-text-muted); font-style: italic; }
  :global(.wallpaper-attribution a) { color: var(--color-accent-text, var(--accent-text)); text-underline-offset: .16em; }
  :global(.wallpaper-attribution a:focus-visible) { outline: 3px solid var(--color-state-focus, var(--accent)); outline-offset: 2px; }
</style>
