<script lang="ts">
  import { CYBERPUNK_DECK, loadCyberpunkImages } from './lib/cyberpunk-art.svelte';
  import { onMount } from 'svelte';
  import { t } from './lib/i18n';
  import type { Locale } from './lib/reading-types';
  import ReadingFlow from './lib/components/ReadingFlow.svelte';
  import ReadingHistory from './lib/components/ReadingHistory.svelte';
  import ProfileRecovery from './lib/components/ProfileRecovery.svelte';
  import AppOrnament from './lib/components/AppOrnament.svelte';
  import YumikoCompanion from './lib/components/YumikoCompanion.svelte';
  import YumikoChat from './lib/components/YumikoChat.svelte';
  import { initializeYumikoAi } from './lib/yumiko-ai.svelte';
  import { appearanceStyle, loadAppearance, resolveAppearanceMode, saveAppearance, type AppearancePreferences, type ColorScheme } from './lib/appearance';
import { availableVisualDeck, cardFrames, type CardFrameId, type VisualDeckId } from './lib/visual-assets';
  import { getWallpaper } from './lib/wallpapers';
  import { loadCustomWallpaperUrl } from './lib/custom-wallpapers';

  type Section = 'archive' | 'reading' | 'cabinet' | 'journal' | 'settings';
  let activeSection = $state<Section>('archive');
  let recoveryOpen = $state(false);
  $effect(() => { if (activeSection !== 'settings') recoveryOpen = false; });
  $effect(() => {
    if (activeSection === 'archive' || activeSection === 'reading') window.scrollTo(0, 0);
  });
  let historyLoad = $state.raw<{ loading: boolean; failedRequest?: number }>({ loading: false });
  const localeKey = 'fluffytarrot.locale.v1';
  let locale = $state<Locale>('en');
  let restoreReadingId = $state<{ id: string; nonce: number; question: string; spreadName: string } | null>(null);
  let newReadingToken = $state(0);
  let selectedVisualDeckId = $state<VisualDeckId>('heartspun_tarot');
  let selectedCardFrameId = $state<CardFrameId>('classic-antique');
  const systemColorScheme = typeof window.matchMedia === 'function'
    ? window.matchMedia('(prefers-color-scheme: dark)')
    : undefined;
  function readSystemScheme(): ColorScheme {
    return systemColorScheme?.matches ? 'dark' : 'light';
  }
  let systemScheme = $state(readSystemScheme());
  let appearance = $state<AppearancePreferences>(loadAppearance());
  let resolvedMode = $derived(resolveAppearanceMode(appearance.appearanceMode, systemScheme));
  let customWallpaperUrl = $state<string | null>(null);
  let shellStyle = $derived.by(() => {
    const wallpaper = getWallpaper(appearance.wallpaperId);
    const wallpaperSrc = wallpaper?.src ?? (appearance.wallpaperId?.startsWith('custom:') ? customWallpaperUrl : null);
    const wallpaperImage = wallpaperSrc ? `url("${wallpaperSrc}")` : 'none';
    const overlay = appearance.theme === 'cyberpunk-neon' && resolvedMode === 'dark' && !wallpaperSrc ? 1 : appearance.wallpaperOverlay;
    return `${appearanceStyle(appearance.theme, resolvedMode, appearance.custom)};--wallpaper-image:${wallpaperImage};--wallpaper-opacity:${appearance.wallpaperOpacity};--wallpaper-overlay:${overlay};--wallpaper-blur:${appearance.wallpaperBlur}px;--wallpaper-fit:${appearance.wallpaperFit};--wallpaper-position:${appearance.wallpaperPosition}`;
  });
  const sections: Section[] = ['archive', 'reading', 'cabinet', 'journal', 'settings'];

  onMount(() => {
    initializeYumikoAi();
    const syncSystemScheme = () => { systemScheme = readSystemScheme(); };
    if (systemColorScheme?.addEventListener) systemColorScheme.addEventListener('change', syncSystemScheme);
    else systemColorScheme?.addListener?.(syncSystemScheme);
    syncSystemScheme();
    if (appearance.wallpaperId?.startsWith('custom:')) void loadCustomWallpaperUrl(appearance.wallpaperId).then((url) => { customWallpaperUrl = url; }).catch(() => { customWallpaperUrl = null; });
    try {
      const language = window.localStorage.getItem(localeKey);
      if (language === 'en' || language === 'ru' || language === 'uk') locale = language;
      const saved = window.localStorage.getItem('furry-arcana.visual-deck');
      let savedDeck: { id?: unknown; version?: unknown } | null = null;
      if (saved) {
        try { savedDeck = JSON.parse(saved) as { id?: unknown; version?: unknown }; }
        catch { savedDeck = { id: saved }; } // Migrate the legacy plain-ID preference.
      }
      const storedDeck = typeof savedDeck?.id === 'string'
        ? availableVisualDeck(savedDeck.id, typeof savedDeck.version === 'number' ? savedDeck.version : undefined)
        : undefined;
      selectedVisualDeckId = storedDeck?.id ?? 'heartspun_tarot';
      if (window.localStorage.getItem('fluffytarrot.cyberpunk-import.v1') || savedDeck?.id === CYBERPUNK_DECK) {
        void loadCyberpunkImages().then(() => {
          if (savedDeck?.id === CYBERPUNK_DECK && window.localStorage.getItem('furry-arcana.visual-deck') === saved
            && availableVisualDeck(CYBERPUNK_DECK, Number(savedDeck.version))) selectedVisualDeckId = CYBERPUNK_DECK;
        }).catch(() => { /* A failed local-art read must leave the saved preference recoverable. */ });
      }
      const oldFrameDeck = savedDeck?.id === 'heartspun_cyberpunk';
      const savedFrame = window.localStorage.getItem('fluffytarrot.card-frame.v1');
      selectedCardFrameId = oldFrameDeck ? 'neon-cyberpunk'
        : cardFrames.some((frame) => frame.id === savedFrame) ? savedFrame as CardFrameId
        : 'classic-antique';
      if (savedFrame === 'classic' || !savedFrame) window.localStorage.setItem('fluffytarrot.card-frame.v1', selectedCardFrameId);
      if (oldFrameDeck) window.localStorage.setItem('furry-arcana.visual-deck', JSON.stringify({ id: 'heartspun_tarot', version: 1 }));
    } catch {
      selectedVisualDeckId = 'heartspun_tarot';
    }
    const updateTimer = window.setTimeout(() => {
      void import('./lib/updates.svelte').then(({ checkForUpdates }) => checkForUpdates(true)).catch(() => {});
    }, 3000);
    return () => {
      if (systemColorScheme?.removeEventListener) systemColorScheme.removeEventListener('change', syncSystemScheme);
      else systemColorScheme?.removeListener?.(syncSystemScheme);
      window.clearTimeout(updateTimer);
    };
  });

  function chooseVisualDeck(deckId: string): void {
    const deck = availableVisualDeck(deckId);
    if (!deck) return;
    selectedVisualDeckId = deck.id;
    try { window.localStorage.setItem('furry-arcana.visual-deck', JSON.stringify({ id: deck.id, version: deck.version })); } catch { /* The in-memory choice still applies for this session. */ }
  }

  function chooseCardFrame(frameId: string): void {
    if (!cardFrames.some((frame) => frame.id === frameId)) return;
    selectedCardFrameId = frameId as CardFrameId;
    try { window.localStorage.setItem('fluffytarrot.card-frame.v1', selectedCardFrameId); } catch { /* The in-memory choice still applies for this session. */ }
  }

  function updateAppearance(patch: Partial<AppearancePreferences>): void {
    appearance = { ...appearance, ...patch, custom: patch.custom ?? appearance.custom };
    if (patch.wallpaperId?.startsWith('custom:')) void loadCustomWallpaperUrl(patch.wallpaperId).then((url) => { customWallpaperUrl = url; }).catch(() => { customWallpaperUrl = null; });
    else if (patch.wallpaperId !== undefined) customWallpaperUrl = null;
    try { saveAppearance(window.localStorage, appearance); } catch { /* The current session keeps the preference even if storage is unavailable. */ }
  }

  function openReading(id: string, context: { question: string; spreadName: string }): void {
    restoreReadingId = { id, nonce: Date.now(), ...context };
    activeSection = 'reading';
  }
  function startNewReading(): void {
    activeSection = 'reading';
    restoreReadingId = null;
    newReadingToken += 1;
  }
</script>

<svelte:head>
  <title>FluffyTarrot · {t(locale, 'archive')}</title>
  <meta name="color-scheme" content={resolvedMode} />
</svelte:head>

<div class="app-shell" data-theme={appearance.theme} data-color-scheme={resolvedMode} style={shellStyle}>
  <aside class="rail" aria-label={t(locale, 'archive')}>
    {#if appearance.showOrnaments}
      <AppOrnament ornamentStyle={appearance.ornamentStyle} intensity={appearance.ornamentIntensity} scale={appearance.ornamentScale} placement="sidebar" />
    {/if}
    <a class="wordmark" href="#archive" onclick={() => (activeSection = 'archive')} aria-label={`FluffyTarrot · ${t(locale, 'archive')}`}>
      <span class="wordmark-text">FluffyTarrot</span>
    </a>

    <nav aria-label={t(locale, 'archive')}>
      {#each sections as section}
        <button
          class:active={activeSection === section}
          class="nav-item"
          aria-current={activeSection === section ? 'page' : undefined}
          onclick={() => (activeSection = section)}
        >
          <span>{t(locale, section)}</span>
        </button>
      {/each}
    </nav>

  </aside>

  <main id="archive" class="main-panel">
    <header class="topline">
      {#if appearance.showOrnaments}
        <AppOrnament ornamentStyle={appearance.ornamentStyle} intensity={appearance.ornamentIntensity} scale={appearance.ornamentScale} placement="header" />
      {/if}
      <div class="topline-controls">
        <YumikoChat {locale} mascotStyle={appearance.showMascot ? appearance.yumikoStyle : undefined} />
        <label class="language-control"><span>{t(locale, 'language')}</span>
          <select aria-label={t(locale, 'language')} value={locale} onchange={(event) => {
            locale = event.currentTarget.value as Locale;
            try { window.localStorage.setItem(localeKey, locale); } catch { /* Session preference remains available. */ }
          }}>
            <option value="en">EN</option><option value="ru">RU</option><option value="uk">UK</option>
          </select>
        </label>
      </div>
    </header>

    {#if activeSection === 'archive'}
      <section class="welcome" class:with-companion={appearance.showMascot} aria-labelledby="welcome-heading">
        <div class="welcome-copy">
          <h1 id="welcome-heading">{t(locale, 'welcomeTitle')}</h1>
          <p class="intro">{t(locale, 'welcomeBody')}</p>
          <button class="start-reading" onclick={() => (activeSection = 'reading')}>{t(locale, 'startReading')} <span aria-hidden="true">↗</span></button>
        </div>
        {#if appearance.showMascot}
          <div class="welcome-companion">
            <YumikoCompanion
              style={appearance.yumikoStyle}
              label={t(locale, 'moveYumiko')}
              resetLabel={t(locale, 'resetYumikoPosition')}
              waiting={historyLoad.loading}
              failedRequest={historyLoad.failedRequest}
            />
          </div>
        {/if}
      </section>
      <ReadingHistory
        {locale}
        active={activeSection === 'archive'}
        compact
        onLoadStateChange={(loading, failedRequest) => { historyLoad = { loading, failedRequest }; }}
        onViewAll={() => (activeSection = 'journal')}
        onOpen={openReading}
        onNewReading={startNewReading}
      />
    {:else if activeSection === 'journal'}
      <ReadingHistory {locale} active={activeSection === 'journal'} onOpen={openReading} onNewReading={startNewReading} />
    {:else if activeSection === 'settings'}
      {#await import('./lib/components/Settings.svelte')}
        <p role="status">{t(locale, 'settings')}</p>
      {:then { default: Settings }}
        <Settings {locale} {selectedVisualDeckId} {selectedCardFrameId} {appearance} {resolvedMode} onDeckChange={chooseVisualDeck} onFrameChange={chooseCardFrame} onAppearanceChange={updateAppearance} />
        <details class="data-recovery" bind:open={recoveryOpen}>
          <summary>{t(locale, 'dataRecovery')}</summary>
          {#if recoveryOpen}<ProfileRecovery {locale} />{/if}
        </details>
      {:catch}
        <p role="alert">{t(locale, 'genericError')}</p>
      {/await}
    {:else if activeSection === 'cabinet'}
      {#await import('./lib/components/CardCabinet.svelte')}
        <p role="status">{t(locale, 'cabinet')}</p>
      {:then { default: CardCabinet }}
        <CardCabinet {locale} visualDeckId={selectedVisualDeckId} frameId={selectedCardFrameId} cyberpunkCardSkin={appearance.cyberpunkCardSkin} showArtworkAuthors={appearance.showArtworkAuthors} />
      {:catch}
        <p role="alert">{t(locale, 'genericError')}</p>
      {/await}
    {/if}

    <section class:hidden={activeSection !== 'reading'} class="reading-host" aria-hidden={activeSection !== 'reading'}>
      <ReadingFlow
        active={activeSection === 'reading'}
        {locale}
        {selectedVisualDeckId}
        frameId={selectedCardFrameId}
        cyberpunkCardSkin={appearance.cyberpunkCardSkin}
        {newReadingToken}
        {restoreReadingId}
        showArtworkAuthors={appearance.showArtworkAuthors}
        showYumikoIdentity={appearance.showYumikoIdentity}
        mascotStyle={appearance.showMascot ? appearance.yumikoStyle : undefined}
        onReturnHistory={() => (activeSection = 'journal')}
      />
    </section>

  </main>
</div>
