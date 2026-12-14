<script lang="ts">
  import { onMount } from 'svelte';
  import type { Locale } from '../reading-types';
  import type { AppearancePreferences } from '../appearance';
  import { importCustomWallpaper, listCustomWallpapers, loadCustomWallpaperUrl, removeCustomWallpaper, type CustomWallpaper } from '../custom-wallpapers';
  import { wallpaperCatalog } from '../wallpapers';
  import { t } from '../i18n';
  import ExternalLink from './ExternalLink.svelte';
  import WallpaperAttribution from './WallpaperAttribution.svelte';

  let { locale, appearance, onAppearanceChange }: {
    locale: Locale;
    appearance: AppearancePreferences;
    onAppearanceChange: (patch: Partial<AppearancePreferences>) => void;
  } = $props();

  let previewId = $state('');
  let previewWallpaper = $derived(wallpaperCatalog.find((wallpaper) => wallpaper.id === previewId));
  let customWallpapers = $state<Omit<CustomWallpaper, 'blob'>[]>([]);
  let customWallpapersLoaded = $state(false);
  let customImageUrls = $state<Record<string, string>>({});
  let customPreviewUrl = $state<string | null>(null);
  let importError = $state('');
  let creator = $state('');
  let sourceUrl = $state('');
  let previewLoadToken = 0;

  onMount(() => {
    void listCustomWallpapers().then(async (items) => {
      customWallpapers = items;
      customWallpapersLoaded = true;
      const entries = await Promise.all(items.map(async (item) => [item.id, await loadCustomWallpaperUrl(item.id)] as const));
      customImageUrls = Object.fromEntries(entries.filter((entry): entry is readonly [string, string] => entry[1] !== null));
    }).catch(() => { importError = t(locale, 'wallpaperStorageError'); });
  });

  $effect(() => {
    const appliedId = appearance.wallpaperId;
    if (appliedId && wallpaperCatalog.some((wallpaper) => wallpaper.id === appliedId)) {
      previewId = appliedId;
    } else if (appliedId?.startsWith('custom:')) {
      if (customWallpapers.some((wallpaper) => wallpaper.id === appliedId)) previewId = appliedId;
      else if (customWallpapersLoaded) {
        previewId = wallpaperCatalog[0]?.id ?? '';
        onAppearanceChange({ wallpaperId: null });
      }
    } else if (!previewId || !wallpaperCatalog.some((wallpaper) => wallpaper.id === previewId) && !customWallpapers.some((wallpaper) => wallpaper.id === previewId)) {
      previewId = wallpaperCatalog[0]?.id ?? '';
    }
  });

  $effect(() => {
    const id = previewId;
    const token = ++previewLoadToken;
    customPreviewUrl = null;
    if (id.startsWith('custom:')) void loadCustomWallpaperUrl(id).then((url) => { if (token === previewLoadToken) customPreviewUrl = url; }).catch(() => { if (token === previewLoadToken) customPreviewUrl = null; });
    else customPreviewUrl = null;
  });

  async function importImage(event: Event): Promise<void> {
    const input = event.currentTarget as HTMLInputElement;
    const file = input.files?.[0];
    if (!file) return;
    importError = '';
    try {
      const added = await importCustomWallpaper(file, creator, sourceUrl);
      customWallpapers = [...customWallpapers, added];
      previewId = added.id;
      const url = await loadCustomWallpaperUrl(added.id);
      if (url) customImageUrls = { ...customImageUrls, [added.id]: url };
      creator = '';
      sourceUrl = '';
    } catch (error) {
      const code = error instanceof Error ? error.message : '';
      const key = code === 'size' ? 'wallpaperImportSizeError' : code === 'type' ? 'wallpaperImportTypeError' : code === 'signature' ? 'wallpaperImportContentError' : code === 'dimensions' ? 'wallpaperImportDimensionsError' : code === 'source' ? 'wallpaperImportSourceError' : 'wallpaperImportError';
      importError = t(locale, key);
    } finally { input.value = ''; }
  }

  async function removeImage(id: string): Promise<void> {
    await removeCustomWallpaper(id);
    customWallpapers = customWallpapers.filter((item) => item.id !== id);
    const { [id]: _removedUrl, ...remainingUrls } = customImageUrls;
    customImageUrls = remainingUrls;
    if (previewId === id) previewId = wallpaperCatalog[0]?.id ?? '';
    if (appearance.wallpaperId === id) onAppearanceChange({ wallpaperId: null });
  }
</script>

<section class="wallpapers" aria-labelledby="wallpapers-title">
  <h2 id="wallpapers-title">{t(locale, 'wallpapers')}</h2>
  <p class="description">{t(locale, 'wallpaperGalleryDescription')}</p>
  <div class="wallpaper-grid" aria-label={t(locale, 'wallpapers')}>
    {#each wallpaperCatalog as wallpaper (wallpaper.id)}
      <article class="wallpaper-card" class:applied={appearance.wallpaperId === wallpaper.id}>
        <button class="thumbnail" type="button" aria-pressed={appearance.wallpaperId === wallpaper.id} onclick={() => { previewId = wallpaper.id; onAppearanceChange({ wallpaperId: wallpaper.id }); }}>
          <img src={wallpaper.src} alt={wallpaper.title[locale]} loading="lazy" decoding="async" />
          <span class="thumbnail-title">{wallpaper.title[locale]}</span>
          {#if appearance.wallpaperId === wallpaper.id}<span class="applied-badge">{t(locale, 'selectedWallpaper')}</span>{/if}
        </button>
        <WallpaperAttribution {wallpaper} {locale} />
      </article>
    {/each}
    {#each customWallpapers as wallpaper (wallpaper.id)}
      <article class="wallpaper-card" class:applied={appearance.wallpaperId === wallpaper.id}>
        <button class="thumbnail" type="button" aria-pressed={appearance.wallpaperId === wallpaper.id} onclick={() => { previewId = wallpaper.id; onAppearanceChange({ wallpaperId: wallpaper.id }); }}>
          {#if customImageUrls[wallpaper.id]}<img src={customImageUrls[wallpaper.id]} alt={wallpaper.title} decoding="async" />{/if}
          <span class="thumbnail-title">{wallpaper.title}</span>
          {#if appearance.wallpaperId === wallpaper.id}<span class="applied-badge">{t(locale, 'selectedWallpaper')}</span>{/if}
        </button>
        <details class="custom-attribution"><summary>{t(locale, 'artist')}: {wallpaper.creator || t(locale, 'userProvidedImage')} <span aria-hidden="true">⌄</span></summary><div><p>{wallpaper.title}</p>{#if wallpaper.creator}<p>{t(locale, 'artist')}: {wallpaper.creator}</p>{/if}{#if wallpaper.sourceUrl}<p>{t(locale, 'source')}: <ExternalLink href={wallpaper.sourceUrl} {locale}>{t(locale, 'openSource')}</ExternalLink></p>{/if}</div></details>
        <button class="remove-button" type="button" onclick={() => void removeImage(wallpaper.id)}>{t(locale, 'removeWallpaper')}</button>
      </article>
    {/each}
  </div>

  {#if previewWallpaper || (previewId.startsWith('custom:') && customPreviewUrl)}
    <div class="preview-panel">
      <div class="preview-image-wrap">
        {#if previewWallpaper}<img
          src={previewWallpaper.src}
          alt={previewWallpaper.title[locale]}
          loading="lazy"
          decoding="async"
          style={`object-fit:${appearance.wallpaperFit};object-position:${appearance.wallpaperPosition};opacity:${appearance.wallpaperOpacity};filter:blur(${appearance.wallpaperBlur}px)`}
        />
        {:else}<img src={customPreviewUrl ?? ''} alt={customWallpapers.find((item) => item.id === previewId)?.title ?? ''} decoding="async" style={`object-fit:${appearance.wallpaperFit};object-position:${appearance.wallpaperPosition};opacity:${appearance.wallpaperOpacity};filter:blur(${appearance.wallpaperBlur}px)`} />{/if}
        <div class="preview-overlay" style={`opacity:${appearance.wallpaperOverlay}`}></div>
        <strong>{previewWallpaper?.title[locale] ?? customWallpapers.find((item) => item.id === previewId)?.title}</strong>
      </div>
      {#if previewWallpaper}<WallpaperAttribution wallpaper={previewWallpaper} {locale} />{:else}<details class="custom-attribution"><summary>{t(locale, 'artist')}: {customWallpapers.find((item) => item.id === previewId)?.creator || t(locale, 'userProvidedImage')} <span aria-hidden="true">⌄</span></summary><p>{customWallpapers.find((item) => item.id === previewId)?.title}</p></details>{/if}
      <button class="apply-button" type="button" onclick={() => onAppearanceChange({ wallpaperId: previewId })}>{t(locale, 'applyWallpaper')}</button>
      <div class="controls">
        <label>{t(locale, 'wallpaperFit')}
          <select value={appearance.wallpaperFit} onchange={(event) => onAppearanceChange({ wallpaperFit: event.currentTarget.value as AppearancePreferences['wallpaperFit'] })}>
            <option value="cover">{t(locale, 'wallpaperCover')}</option>
            <option value="contain">{t(locale, 'wallpaperContain')}</option>
          </select>
        </label>
        <label>{t(locale, 'wallpaperPosition')}
          <select value={appearance.wallpaperPosition} onchange={(event) => onAppearanceChange({ wallpaperPosition: event.currentTarget.value as AppearancePreferences['wallpaperPosition'] })}>
            <option value="center">{t(locale, 'wallpaperCenter')}</option><option value="top">{t(locale, 'wallpaperTop')}</option><option value="bottom">{t(locale, 'wallpaperBottom')}</option><option value="left">{t(locale, 'wallpaperLeft')}</option><option value="right">{t(locale, 'wallpaperRight')}</option>
          </select>
        </label>
        <label>{t(locale, 'wallpaperOpacity')} <output>{Math.round(appearance.wallpaperOpacity * 100)}%</output>
          <input type="range" min="0.1" max="0.8" step="0.05" value={appearance.wallpaperOpacity} oninput={(event) => onAppearanceChange({ wallpaperOpacity: Number(event.currentTarget.value) })} />
        </label>
        <label>{t(locale, 'wallpaperOverlay')} <output>{Math.round(appearance.wallpaperOverlay * 100)}%</output>
          <input type="range" min="0" max="0.95" step="0.05" value={appearance.wallpaperOverlay} oninput={(event) => onAppearanceChange({ wallpaperOverlay: Number(event.currentTarget.value) })} />
        </label>
        <label>{t(locale, 'wallpaperBlur')} <output>{appearance.wallpaperBlur}px</output>
          <input type="range" min="0" max="8" step="1" value={appearance.wallpaperBlur} oninput={(event) => onAppearanceChange({ wallpaperBlur: Number(event.currentTarget.value) })} />
        </label>
      </div>
      <button class="restore-button" type="button" onclick={() => onAppearanceChange({ wallpaperId: null })}>{t(locale, 'restoreDefaultWallpaper')}</button>
    </div>
  {/if}
  <fieldset class="import-panel">
    <legend>{t(locale, 'importWallpaper')}</legend>
    <label>{t(locale, 'creatorOptional')}<input bind:value={creator} maxlength="100" /></label>
    <label>{t(locale, 'sourceOptional')}<input bind:value={sourceUrl} type="url" placeholder="https://" /></label>
    <label>{t(locale, 'chooseImage')}<input type="file" accept="image/png,image/jpeg,image/webp" onchange={(event) => void importImage(event)} /></label>
    {#if importError}<p class="error" role="alert">{importError}</p>{/if}
  </fieldset>
</section>

<style>
  .wallpapers { display: grid; gap: 10px; }
  h2 { margin: 0 0 2px; }
  .description { margin: 0; color: var(--color-text-muted); font-size: .92rem; }
  .wallpaper-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(190px, 1fr)); gap: 12px; }
  .wallpaper-card { min-width: 0; overflow: hidden; border: 1px solid var(--color-border-subtle); border-radius: 13px; background: var(--color-surface-secondary); }
  .wallpaper-card.applied { border: 2px solid var(--color-accent-primary); box-shadow: 0 0 0 1px var(--accent); }
  .thumbnail { display: grid; width: 100%; min-height: 150px; position: relative; padding: 0; border: 0; background: var(--color-background); color: var(--color-text-primary); cursor: pointer; text-align: left; }
  .thumbnail img { width: 100%; height: 132px; object-fit: cover; }
  .thumbnail-title { padding: 9px 10px; font-weight: 600; font-size: .9rem; }
  .applied-badge { position: absolute; top: 8px; right: 8px; padding: 4px 8px; border-radius: 20px; background: var(--color-surface-primary); color: var(--color-text-primary); font-size: .72rem; box-shadow: 0 2px 8px #0003; }
  .thumbnail:focus-visible, button:focus-visible, select:focus-visible, input:focus-visible { outline: 3px solid var(--color-state-focus); outline-offset: 2px; }
  .preview-panel { display: grid; gap: 12px; padding: 12px; border: 1px solid var(--color-border-subtle); border-radius: 14px; background: var(--color-surface-secondary); }
  .preview-image-wrap { position: relative; width: 100%; height: clamp(180px, 28vh, 280px); overflow: hidden; border-radius: 10px; background: var(--color-background); }
  .preview-image-wrap img { width: 100%; height: 100%; }
  .preview-overlay { position: absolute; inset: 0; pointer-events: none; background: var(--color-overlay); }
  .preview-image-wrap strong { position: absolute; inset: auto 14px 12px; color: var(--color-text-primary); text-shadow: 0 1px 4px var(--surface); }
  .apply-button, .restore-button { width: fit-content; min-height: 40px; padding: 8px 13px; border: 1px solid var(--color-accent-primary); border-radius: 9px; background: var(--color-accent-primary); color: var(--color-text-inverse); font-weight: 600; cursor: pointer; }
  .restore-button { background: transparent; color: var(--color-text-primary); }
  .controls { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: 10px 14px; }
  .controls label { display: grid; gap: 5px; color: var(--color-text-primary); font-size: .86rem; }
  .controls select { min-height: 38px; padding: 5px 8px; border: 1px solid var(--color-input-border); border-radius: 8px; background: var(--color-input-background); color: var(--color-input-text); }
  .controls input[type='range'] { width: 100%; accent-color: var(--color-accent-primary); }
  .import-panel { display: grid; gap: 10px; margin: 8px 0 0; padding: 14px; border: 1px solid var(--color-border-subtle); border-radius: 12px; }
  .import-panel label { display: grid; gap: 5px; }
  .import-panel input:not([type='file']) { min-height: 36px; padding: 6px 8px; border: 1px solid var(--color-input-border); border-radius: 8px; background: var(--color-input-background); color: var(--color-input-text); }
  .custom-attribution { padding: 8px; border-top: 1px solid var(--color-border-subtle); }
  .custom-attribution summary { display: flex; justify-content: space-between; cursor: pointer; font-weight: 600; }
  .custom-attribution p { margin: 6px 0; font-size: .88rem; }
  .remove-button { margin: 0 8px 8px; min-height: 34px; border: 1px solid var(--color-control-border); border-radius: 8px; background: var(--color-control-background); color: var(--color-control-text); }
  .error { color: var(--color-status-error); }
  output { color: var(--color-text-muted); font-variant-numeric: tabular-nums; }
</style>
