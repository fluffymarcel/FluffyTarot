<script lang="ts">
  import { CYBERPUNK_DECK, CYBERPUNK_SOURCE, cyberpunkImageCount } from '../cyberpunk-art.svelte';
  import type { Locale } from '../reading-types';
  import type { AppearancePreferences, ColorScheme, CyberpunkCardSkin, CustomPalette, OrnamentStyle, ThemeId } from '../appearance';
  import { appearanceStyle, DEFAULT_APPEARANCE, isAppearanceMode, isIllustratedOrnament } from '../appearance';
  import { t, type MessageKey } from '../i18n';
  import { isYumikoStyle, type YumikoStyle } from '../yumiko-animation';
  import { wallpaperCatalog } from '../wallpapers';
  import ExternalLink from './ExternalLink.svelte';
  import WallpaperAttribution from './WallpaperAttribution.svelte';
  import WallpaperGallery from './WallpaperGallery.svelte';
  import AppOrnament from './AppOrnament.svelte';
  import OrnamentMotif from './OrnamentMotif.svelte';
  import { approvedVisualAssets, artworkForCard, cardFrames, visualDeckRegistry, type CardFrameId, type VisualDeckId } from '../visual-assets';
  import LocalAiManager from './LocalAiManager.svelte';
  import Updates from './Updates.svelte';
  import CardFrame from './CardFrame.svelte';
  import YumikoSprite from './YumikoSprite.svelte';

  let { locale, selectedVisualDeckId, selectedCardFrameId, appearance, resolvedMode, onDeckChange, onFrameChange, onAppearanceChange }: {
    locale: Locale;
    selectedVisualDeckId: string;
    selectedCardFrameId: CardFrameId;
    appearance: AppearancePreferences;
    resolvedMode: ColorScheme;
    onDeckChange: (deckId: string) => void;
    onFrameChange: (frameId: string) => void;
    onAppearanceChange: (patch: Partial<AppearancePreferences>) => void;
  } = $props();

  const yumikoStyleLabels: Record<YumikoStyle, MessageKey> = {
    main: 'yumikoStyleMain',
    capri: 'yumikoStyleCapri',
    misty: 'yumikoStyleMisty',
    unicorn: 'yumikoStyleUnicorn',
  };

  const previewSchemes = ['light', 'dark'] as const;

  const cyberpunkSkins: Array<{ id: CyberpunkCardSkin | null; label: Parameters<typeof t>[1] }> = [
    { id: null, label: 'cyberpunkSkinUseFrame' },
    { id: 'original', label: 'cyberpunkSkinOriginal' },
    { id: 'night-city-neon', label: 'cyberpunkSkinNeon' },
  ];
  const cyberpunkDeck = visualDeckRegistry.find((deck) => deck.id === CYBERPUNK_DECK);

  const themes: Array<{ id: ThemeId; key: Parameters<typeof t>[1]; description: Parameters<typeof t>[1]; swatch: string }> = [
    { id: 'lavender-sky', key: 'themeLavender', description: 'themeLavenderDescription', swatch: '#b7addd' },
    { id: 'moonlit-ink', key: 'themeMoonlit', description: 'themeMoonlitDescription', swatch: '#26334c' },
    { id: 'rose-quartz', key: 'themeRose', description: 'themeRoseDescription', swatch: '#d8aab9' },
    { id: 'forest-oracle', key: 'themeForest', description: 'themeForestDescription', swatch: '#6e9d83' },
    { id: 'cyberpunk-neon', key: 'themeCyberpunk', description: 'themeCyberpunkDescription', swatch: 'linear-gradient(135deg,#10080e 28%,#ff003c 30% 56%,#2e0d25 58% 78%,#72eaf8 80%)' },
    { id: 'cyberpunk-2077', key: 'themeCyberpunk2077', description: 'themeCyberpunk2077Description', swatch: 'linear-gradient(145deg,#170005 30%,#000 58%,#ff003c 59% 71%,#72eaf8 72%)' },
    { id: 'high-contrast', key: 'themeContrast', description: 'themeContrastDescription', swatch: '#000000' },
    { id: 'custom', key: 'themeCustom', description: 'themeCustomDescription', swatch: 'conic-gradient(#fb4b4b,#ffd642,#55be73,#54b8ef,#a469df,#fb4b4b)' },
  ];
  const ornaments: Array<{ id: OrnamentStyle; key: Parameters<typeof t>[1] }> = [
    { id: 'floral', key: 'ornamentFloral' },
    { id: 'celestial', key: 'ornamentCelestial' },
    { id: 'lightning', key: 'ornamentLightning' },
    { id: 'neon', key: 'ornamentNeon' },
    { id: 'minimal', key: 'ornamentMinimal' },
    { id: 'paw-trails', key: 'ornamentPawTrails' },
    { id: 'paws-and-hearts', key: 'ornamentPawsHearts' },
    { id: 'kitten-garden', key: 'ornamentKittenGarden' },
    { id: 'unicorn-dreams', key: 'ornamentUnicornDreams' },
    { id: 'pastel-magic', key: 'ornamentPastelMagic' },
  ];

  function updatePalette(key: keyof CustomPalette, value: string): void {
    if (!/^#[\da-f]{6}$/i.test(value)) return;
    onAppearanceChange({ custom: { ...appearance.custom, [key]: value } });
  }
  function updateRgb(key: keyof CustomPalette, value: string): void {
    const parts = value.split(/[ ,]+/).map(Number);
    if (parts.length !== 3 || parts.some((part) => !Number.isInteger(part) || part < 0 || part > 255)) return;
    updatePalette(key, `#${parts.map((part) => part.toString(16).padStart(2, '0')).join('')}`);
  }
  function rgb(hex: string): string { return hex.slice(1).match(/.{2}/g)!.map((part) => String(parseInt(part, 16))).join(', '); }
  const cardArtworkCredits = approvedVisualAssets.filter((asset) => asset.category === 'tarot_card_art');
</script>

<section class="settings" aria-labelledby="settings-title">
  <h1 id="settings-title">{t(locale, 'settings')}</h1>
  <section class="setting-group" aria-labelledby="appearance-title">
    <h2 id="appearance-title">{t(locale, 'appearance')}</h2>
    <label class="check-row">
      <span>{t(locale, 'appearanceMode')}</span>
      <select value={appearance.appearanceMode} aria-describedby="appearance-mode-description" onchange={(event) => {
        const mode = event.currentTarget.value;
        if (isAppearanceMode(mode)) onAppearanceChange({ appearanceMode: mode });
      }}>
        <option value="system">{t(locale, 'appearanceModeSystem')}</option>
        <option value="light">{t(locale, 'appearanceModeLight')}</option>
        <option value="dark">{t(locale, 'appearanceModeDark')}</option>
      </select>
    </label>
    <p id="appearance-mode-description">{t(locale, 'appearanceModeDescription')}</p>
    {#if appearance.appearanceMode === 'system'}
      <p role="status">{t(locale, resolvedMode === 'dark' ? 'appearanceModeResolvedDark' : 'appearanceModeResolvedLight')}</p>
    {/if}
    <fieldset class="theme-grid">
      <legend>{t(locale, 'theme')}</legend>
      {#each themes as item}
        <label class="theme-choice" class:selected={appearance.theme === item.id}>
          <input type="radio" name="theme" value={item.id} checked={appearance.theme === item.id} onchange={() => onAppearanceChange({ theme: item.id })} />
          <span class="swatch" style={`--swatch:${item.swatch}`}></span><span><strong>{t(locale, item.key)}</strong><small>{t(locale, item.description)}</small></span>
        </label>
      {/each}
    </fieldset>

    <div class="palette-previews" role="group" aria-label={t(locale, 'themePreview')}>
      {#each previewSchemes as scheme (scheme)}
        <div class="palette-variant" aria-current={resolvedMode === scheme ? 'true' : undefined} style={appearanceStyle(appearance.theme, scheme, appearance.custom)}>
          <strong>{t(locale, scheme === 'light' ? 'appearanceModeLight' : 'appearanceModeDark')}</strong>
          <span class="palette-sample" aria-hidden="true"><span>Aa</span><span>Aa</span></span>
        </div>
      {/each}
    </div>

    <fieldset class="ornament-grid">
      <legend>{t(locale, 'ornamentStyle')}</legend>
      {#each ornaments as item}
        <label class="ornament-choice" class:selected={appearance.ornamentStyle === item.id}>
          <input type="radio" name="ornament-style" value={item.id} checked={appearance.ornamentStyle === item.id} onchange={() => onAppearanceChange({ ornamentStyle: item.id })} />
          {#if isIllustratedOrnament(item.id)}
            <span class="ornament-swatch illustrated-swatch" aria-hidden="true">
              <svg viewBox="0 0 96 72" focusable="false"><OrnamentMotif style={item.id} /></svg>
            </span>
          {:else}
            <span class="ornament-swatch" class:floral={item.id === 'floral'} class:celestial={item.id === 'celestial'} class:lightning={item.id === 'lightning'} class:neon={item.id === 'neon'} class:minimal={item.id === 'minimal'} aria-hidden="true"></span>
          {/if}
          <span>{t(locale, item.key)}</span>
        </label>
      {/each}
    </fieldset>
    <div class="ornament-intensity-control">
      <label for="ornament-intensity">{t(locale, 'ornamentIntensity')} <output>{Math.round(appearance.ornamentIntensity * 100)}%</output></label>
      <input id="ornament-intensity" type="range" min="0" max="1" step="0.01" value={appearance.ornamentIntensity} oninput={(event) => onAppearanceChange({ ornamentIntensity: Number(event.currentTarget.value) })} />
    </div>
    <button class="quiet-button" type="button" onclick={() => onAppearanceChange({ ornamentStyle: DEFAULT_APPEARANCE.ornamentStyle, ornamentIntensity: DEFAULT_APPEARANCE.ornamentIntensity })}>{t(locale, 'restoreOrnamentDefaults')}</button>

    {#if appearance.theme === 'custom'}
      <fieldset class="custom-palette">
        <legend>{t(locale, 'customPreview')}</legend>
        {#each [['background', 'backgroundColor'], ['surface', 'surfaceColor'], ['accent', 'accentColor']] as [key, labelKey]}
          {@const colorKey = key as keyof CustomPalette}
          <div class="color-row">
            <label class="color-wheel-label" for={`color-${colorKey}`}><input id={`color-${colorKey}`} class="color-wheel" type="color" value={appearance.custom[colorKey]} aria-label={t(locale, labelKey as Parameters<typeof t>[1])} oninput={(event) => updatePalette(colorKey, event.currentTarget.value)} /><span>{t(locale, labelKey as Parameters<typeof t>[1])}</span></label>
            <label>{t(locale, 'hexValue')}<input class="value-input" type="text" value={appearance.custom[colorKey]} maxlength="7" oninput={(event) => updatePalette(colorKey, event.currentTarget.value)} /></label>
            <label>{t(locale, 'rgbValue')}<input class="value-input rgb" type="text" value={rgb(appearance.custom[colorKey])} inputmode="numeric" oninput={(event) => updateRgb(colorKey, event.currentTarget.value)} /></label>
          </div>
        {/each}
        <button class="quiet-button" type="button" onclick={() => onAppearanceChange({ custom: { ...DEFAULT_APPEARANCE.custom } })}>{t(locale, 'resetColors')}</button>
      </fieldset>
    {/if}

    <label class="check-row"><input type="checkbox" checked={appearance.showArtworkAuthors} onchange={(event) => onAppearanceChange({ showArtworkAuthors: event.currentTarget.checked })} /><span>{t(locale, 'showArtworkAuthors')}</span></label>
    <label class="check-row"><input type="checkbox" checked={appearance.showYumikoIdentity} onchange={(event) => onAppearanceChange({ showYumikoIdentity: event.currentTarget.checked })} /><span>{t(locale, 'showYumikoIdentity')}</span></label>
    <label class="check-row"><input type="checkbox" checked={appearance.showMascot} onchange={(event) => onAppearanceChange({ showMascot: event.currentTarget.checked })} /><span>{t(locale, 'mascot')}</span></label>
    <label class="check-row">
      <span>{t(locale, 'yumikoStyle')}</span>
      <select value={appearance.yumikoStyle} onchange={(event) => {
        const style = event.currentTarget.value;
        if (isYumikoStyle(style)) onAppearanceChange({ yumikoStyle: style });
      }}>
        {#each Object.entries(yumikoStyleLabels) as [id, label] (id)}
          <option value={id}>{t(locale, label)}</option>
        {/each}
      </select>
    </label>
    {#if appearance.showMascot}
      <YumikoSprite style={appearance.yumikoStyle} />
    {/if}
    <div class="preview" aria-label={t(locale, 'themePreview')}>
      <AppOrnament ornamentStyle={appearance.ornamentStyle} intensity={appearance.ornamentIntensity} preview />
      <span>{t(locale, 'themePreview')}</span><strong>{t(locale, 'readingReady')}</strong><p>{t(locale, 'welcomeBody')}</p>
      <small class="ornament-preview-label">{t(locale, 'ornamentPreview')}</small>
    </div>
  </section>

  <section class="setting-group" aria-labelledby="wallpapers-title">
    <WallpaperGallery {locale} {appearance} {onAppearanceChange} />
  </section>

  <section class="setting-group" aria-labelledby="tradition-title">
    <h2 id="tradition-title">{t(locale, 'tradition')}</h2>
    <p class="static-choice">{t(locale, 'rwsTradition')}</p>
  </section>

  <section class="setting-group" aria-labelledby="deck-title">
    <h2 id="deck-title">{t(locale, 'visualDeck')}</h2>
    <div class="deck-grid" role="radiogroup" aria-label={t(locale, 'visualDeck')}>
      {#each visualDeckRegistry as deck (deck.id)}
        <button class="deck-choice" class:selected={selectedVisualDeckId === deck.id} type="button" role="radio" aria-checked={selectedVisualDeckId === deck.id} disabled={!deck.available} onclick={() => onDeckChange(deck.id)}>
          <span class="deck-previews" aria-label={t(locale, deck.id === CYBERPUNK_DECK ? 'cyberpunkPreviews' : 'deckPreviewCards')}>
            {#each deck.previewCardIds as cardId (cardId)}
              {@const previewArt = artworkForCard({ id: deck.id, version: deck.version }, cardId, selectedCardFrameId, appearance.cyberpunkCardSkin)}
              {#if previewArt?.skin}
                <CardFrame frame={previewArt.frame} skin={previewArt.skin} class="deck-skin-preview"><img src={previewArt.url} alt="" loading="lazy" /></CardFrame>
              {:else if previewArt}
                <img src={previewArt.url} alt="" loading="lazy" />
              {/if}
            {/each}
          </span>
          <strong>{t(locale, deck.nameKey as Parameters<typeof t>[1])}</strong>
          <span>{t(locale, deck.descriptionKey as Parameters<typeof t>[1])}</span>
          <small>{deck.id === CYBERPUNK_DECK ? cyberpunkImageCount() : deck.cardCount}/{deck.cardCount} {t(locale, 'cards')} · {t(locale, deck.available ? 'deckAvailable' : 'deckUnavailable')}</small>
          {#if selectedVisualDeckId === deck.id}<span class="deck-selected-badge">✓ {t(locale, 'deckSelected')}</span>{/if}
        </button>
      {/each}
    </div>
    <ExternalLink href={CYBERPUNK_SOURCE} {locale}>{t(locale, 'originalPublication')}</ExternalLink>
  </section>

  <section class="setting-group" aria-labelledby="frame-title">
    <h2 id="frame-title">{t(locale, 'cardFrame')}</h2>
    <div class="frame-grid" role="radiogroup" aria-label={t(locale, 'cardFrame')}>
      {#each cardFrames as frame (frame.id)}
        {@const sampleArt = artworkForCard({ id: selectedVisualDeckId as VisualDeckId, version: visualDeckRegistry.find((deck) => deck.id === selectedVisualDeckId)?.version ?? 1 }, 'major-00-the-fool', frame.id)}
        <button class="frame-choice" class:selected={selectedCardFrameId === frame.id} type="button" role="radio" aria-checked={selectedCardFrameId === frame.id} onclick={() => onFrameChange(frame.id)}>
          <span class="frame-sample" aria-hidden="true"><CardFrame frame={frame.id} class="frame-sample-art">{#if sampleArt}<img src={sampleArt.url} alt="" loading="lazy" />{:else}<span>✦</span>{/if}</CardFrame></span>
          <strong>{t(locale, frame.nameKey as Parameters<typeof t>[1])}</strong>
          <small>{t(locale, frame.descriptionKey as Parameters<typeof t>[1])}</small>
          {#if selectedCardFrameId === frame.id}<span class="frame-selected-badge">✓ {t(locale, 'deckSelected')}</span>{/if}
        </button>
      {/each}
    </div>
  </section>

  {#if cyberpunkDeck}
    <section class="setting-group" aria-labelledby="cyberpunk-skin-title">
      <h2 id="cyberpunk-skin-title">{t(locale, 'cyberpunkCardSkin')}</h2>
      <div class="frame-grid">
        {#each cyberpunkSkins as skin (skin.id)}
          {@const preview = artworkForCard(cyberpunkDeck, cyberpunkDeck.previewCardIds[0], selectedCardFrameId, skin.id)}
          <label class="frame-choice" class:selected={appearance.cyberpunkCardSkin === skin.id}>
            <span class="frame-sample" aria-hidden="true">
              {#if preview}<CardFrame frame={preview.frame} skin={preview.skin} class="frame-sample-art"><img src={preview.url} alt="" loading="lazy" /></CardFrame>{/if}
            </span>
            <strong>{t(locale, skin.label)}</strong>
            <input type="radio" name="cyberpunk-card-skin" checked={appearance.cyberpunkCardSkin === skin.id} onchange={() => onAppearanceChange({ cyberpunkCardSkin: skin.id })} />
          </label>
        {/each}
      </div>
    </section>
  {/if}

  <section class="setting-group" aria-labelledby="local-ai-title"><LocalAiManager {locale} /></section>

  <section class="setting-group" aria-labelledby="updates-title"><Updates {locale} /></section>

  <section class="setting-group credits" aria-labelledby="credits-title">
    <h2 id="credits-title">{t(locale, 'credits')}</h2>
    <ExternalLink href="https://github.com/fluffymarcel/FluffyTarrot/blob/main/CREDITS.md" {locale}>{t(locale, 'openCredits')}</ExternalLink>
    <details class="manifest-credits"><summary>{t(locale, 'cardArtworkCredits')} ({cardArtworkCredits.length})</summary>
      {#each cardArtworkCredits as credit (credit.id)}
        <details><summary>{credit.title}</summary><p>{#each credit.contributors as contributor, index (contributor.role + contributor.publicName)}{#if index} · {/if}{#if contributor.profileUrl}<ExternalLink href={contributor.profileUrl} {locale}>{contributor.publicName ?? contributor.handle ?? contributor.role}</ExternalLink>{:else}{contributor.publicName ?? contributor.handle ?? contributor.role}{/if}{/each} · <ExternalLink href={credit.discoverySourceUrl} {locale}>{t(locale, 'source')}</ExternalLink>{#if credit.originalPublicationUrl} · <ExternalLink href={credit.originalPublicationUrl} {locale}>{t(locale, 'originalPublication')}</ExternalLink>{/if} · {#if credit.license.url}<ExternalLink href={credit.license.url} {locale}>{credit.license.name}</ExternalLink>{:else}{credit.license.name}{/if} · {credit.license.allowedModifications.join(' ')}</p></details>
      {/each}
    </details>
    <h3>{t(locale, 'wallpaperCredits')}</h3>
    {#each wallpaperCatalog as wallpaper (wallpaper.id)}
      <WallpaperAttribution {wallpaper} {locale} />
    {/each}
  </section>
</section>

<style>
  .settings { width: min(100%, 850px); margin: auto; padding: 24px 0 56px; color: var(--color-text-primary); }
  h1 { margin: 0 0 26px; font-size: clamp(2rem, 4vw, 3rem); }
  h2 { margin: 0 0 16px; font-size: 1.2rem; }
  .setting-group, fieldset { margin: 20px 0; padding: 20px; border: 1px solid var(--color-border-subtle); border-radius: 18px; background: var(--color-surface-primary); background: color-mix(in srgb, var(--color-surface-primary) 86%, transparent); box-shadow: 0 12px 32px rgb(30 24 48 / 6%); }
  fieldset { min-width: 0; }
  legend { padding: 0 .4rem; color: var(--color-text-muted); font-weight: 600; }
  fieldset { min-inline-size: 0; }
  .theme-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 175px), 1fr)); gap: 10px; }
  .palette-previews { display: flex; flex-wrap: wrap; gap: var(--gap-inline); }
  .palette-variant { padding: var(--padding-control); border: var(--border-width-default) solid var(--color-control-border); border-radius: var(--radius-small); background: var(--color-background); color: var(--color-text-primary); }
  .palette-variant[aria-current="true"] { outline: var(--border-width-strong) solid var(--color-state-focus); }
  .palette-sample { display: flex; gap: var(--space-1); }
  .palette-sample span { padding: var(--padding-control); border-radius: var(--radius-small); background: var(--color-surface-primary); color: var(--color-text-primary); }
  .palette-sample span + span { background: var(--color-accent-primary); color: var(--color-text-inverse); }
  .deck-grid, .frame-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 220px), 1fr)); gap: 12px; }
  .deck-choice { display: grid; justify-items: start; align-content: start; gap: 8px; min-width: 0; padding: 12px; border: 1px solid var(--color-control-border); border-radius: 12px; background: var(--color-control-background); color: var(--color-control-text); text-align: left; cursor: pointer; }
  .deck-choice.selected { border: 2px solid var(--color-accent-primary); box-shadow: 0 0 0 1px var(--accent); }
  .deck-choice:disabled { cursor: not-allowed; opacity: .7; }
  .deck-choice:focus-visible { outline: 3px solid var(--color-state-focus); outline-offset: 3px; }
  .deck-choice > span:not(.deck-previews):not(.deck-selected-badge) { color: var(--color-text-muted); font-size: .9rem; line-height: 1.45; }
  .deck-choice small { color: var(--color-text-muted); }
  .deck-previews { display: flex; align-items: center; gap: 6px; min-height: 112px; padding: 4px; }
  .deck-previews :global(.deck-skin-preview) { width: clamp(46px, 5vw, 68px); flex: none; }
  .deck-previews :global(.deck-skin-preview img) { width: 100%; border: 0; border-radius: 0; }
  .deck-previews img { display: block; width: clamp(46px, 5vw, 68px); height: auto; max-height: 108px; object-fit: contain; border: 1px solid var(--color-border-subtle); border-radius: 4px; background: #111; box-shadow: 0 4px 10px rgb(24 18 37 / 16%); }
  .frame-choice { display: grid; grid-template-columns: 64px 1fr; align-items: center; gap: 6px 13px; min-height: 112px; padding: 12px; border: 1px solid var(--color-control-border); border-radius: 12px; background: var(--color-control-background); color: var(--color-control-text); text-align: left; cursor: pointer; }
  .frame-choice.selected { border: 2px solid var(--color-accent-primary); }
  .frame-choice small { grid-column: 2; color: var(--color-text-muted); line-height: 1.4; }
  .frame-selected-badge { grid-column: 2; width:fit-content; padding:3px 8px; border-radius:20px; background:color-mix(in srgb,var(--color-accent-primary) 18%,var(--color-surface-primary)); color:var(--color-accent-text); font-size:.78rem; font-weight:700; }
  .frame-choice:focus-visible { outline: 3px solid var(--color-state-focus); outline-offset: 3px; }
  .frame-sample { grid-row: 1 / span 2; width: 58px; height: 86px; display: block; color: var(--color-accent-text); background: transparent; font-size: 1.6rem; }
  .frame-sample :global(.frame-sample-art) { width:100%; height:100%; }
  .frame-sample :global(.frame-sample-art img) { position:relative; z-index:0; display:block; width:100%; height:100%; object-fit:contain; }
  .deck-selected-badge { padding: 3px 8px; border-radius: 20px; background: color-mix(in srgb, var(--color-accent-primary) 18%, var(--color-surface-primary)); color: var(--color-accent-text); font-size: .78rem; font-weight: 700; }
  .ornament-grid { display: grid; grid-template-columns: repeat(auto-fit, minmax(min(100%, 145px), 1fr)); gap: 9px; }
  .ornament-choice { display: flex; align-items: center; gap: 9px; min-height: 42px; padding: 7px 9px; border: 1px solid var(--color-border-subtle); border-radius: 10px; cursor: pointer; }
  .ornament-choice.selected { border-color: var(--color-accent-primary); box-shadow: 0 0 0 1px var(--accent); }
  .ornament-swatch { width: 24px; height: 24px; flex: 0 0 24px; border: 1px solid var(--color-border-subtle); border-radius: 7px; color: var(--color-accent-text); background-color: var(--color-surface-primary); position: relative; overflow: hidden; }
  .illustrated-swatch { width: 32px; flex-basis: 32px; color: var(--color-text-primary); }
  .illustrated-swatch svg { display: block; width: 100%; height: 100%; }
  .ornament-swatch::before, .ornament-swatch::after { content: ''; position: absolute; left: 50%; top: 2px; height: 18px; transform: translateX(-50%); }
  .ornament-swatch.floral::before { width: 10px; border-left: 1px solid currentColor; border-radius: 50%; }
  .ornament-swatch.floral::after { width: 3px; height: 3px; top: 9px; border: 1px solid currentColor; border-radius: 50%; box-shadow: -4px 0 currentColor, 4px 0 currentColor; }
  .ornament-swatch.celestial::before { width: 9px; border-left: 1px dashed currentColor; }
  .ornament-swatch.celestial::after { width: 5px; height: 5px; top: 8px; border: 1px solid currentColor; transform: translateX(-50%) rotate(45deg); }
  .ornament-swatch.lightning::before { width: 8px; background: currentColor; clip-path: polygon(45% 0, 100% 0, 58% 40%, 95% 40%, 15% 100%, 40% 55%, 5% 55%); }
  .ornament-swatch.neon::before { width: 9px; border-left: 1px solid currentColor; border-right: 1px solid currentColor; box-shadow: 0 0 4px currentColor; }
  .ornament-swatch.neon::after { width: 3px; height: 3px; top: 5px; border: 1px solid currentColor; border-radius: 50%; box-shadow: 0 9px currentColor; }
  .ornament-swatch.minimal::before { width: 1px; background: currentColor; }
  .ornament-swatch.minimal::after { width: 3px; height: 3px; top: 9px; border: 1px solid currentColor; transform: translateX(-50%) rotate(45deg); }
  .ornament-intensity-control { display: grid; gap: 7px; max-width: 480px; margin: 12px 0; }
  .ornament-intensity-control label { display: flex; justify-content: space-between; gap: 16px; }
  .ornament-intensity-control output { color: var(--color-accent-text); font-variant-numeric: tabular-nums; }
  .ornament-intensity-control input { accent-color: var(--color-accent-primary); }
  .theme-choice, .check-row { display: flex; align-items: center; gap: 10px; min-height: 44px; padding: 7px 10px; border-radius: 12px; cursor: pointer; }
  .theme-choice { border: 1px solid var(--color-border-subtle); }
  .theme-choice strong, .theme-choice small { display: block; }
  .theme-choice small { margin-top: 3px; color: var(--color-text-muted); font-size: .8rem; line-height: 1.35; }
  .theme-choice.selected { border-color: var(--color-accent-primary); box-shadow: 0 0 0 1px var(--accent); }
  input { accent-color: var(--color-accent-primary); }
  .swatch { width: 27px; height: 27px; flex: 0 0 27px; border-radius: 50%; background: var(--swatch); border: 1px solid rgb(0 0 0 / 22%); }
  .custom-palette { display: grid; gap: 12px; }
  .color-row { display: grid; grid-template-columns: minmax(140px, 1fr) minmax(100px, .7fr) minmax(140px, 1fr); align-items: center; gap: 12px; }
  .color-row > label { display: grid; gap: 5px; color: var(--color-text-muted); font-size: .83rem; }
  .color-wheel-label { display: flex !important; align-items: center; gap: 10px !important; color: var(--color-text-primary) !important; font-size: .95rem !important; }
  .color-wheel { appearance: none; width: 38px; height: 38px; padding: 0; border: 0; border-radius: 50%; background: transparent; overflow: hidden; cursor: pointer; }
  .color-wheel::-webkit-color-swatch-wrapper { padding: 0; }
  .color-wheel::-webkit-color-swatch { border: 2px solid var(--color-surface-primary); border-radius: 50%; }
  .value-input { min-width: 0; width: 100%; min-height: 38px; padding: 6px 9px; border: 1px solid var(--color-input-border); border-radius: 8px; background: var(--color-input-background); color: var(--color-input-text); font: 14px/1.4 ui-monospace, monospace; }
  .preview { display: grid; gap: 7px; margin-top: 16px; padding: 56px 32px; border: 1px solid var(--color-border-subtle); border-radius: 14px; background: var(--color-surface-primary); color: var(--color-text-primary); position: relative; isolation: isolate; overflow: hidden; }
  .preview > :not(.ornament-layer) { position: relative; z-index: 1; }
  .ornament-preview-label { color: var(--color-text-muted); font-size: .85rem; }
  .preview > span { color: var(--color-text-muted); font-size: .92rem; line-height: 1.5; }
  .preview p { margin: 0; font-size: 1rem; line-height: 1.5; }
  .quiet-button { width: fit-content; padding: 8px 12px; border: 1px solid var(--color-accent-primary); border-radius: 8px; background: color-mix(in srgb, var(--color-accent-primary) 15%, var(--color-surface-primary)); color: var(--color-text-primary); }
  .static-choice { margin: 0; padding: 12px; border-radius: 10px; background: var(--color-surface-primary); }
  .credits h3 { margin: 18px 0 0; font-size: 1rem; }
  .manifest-credits { margin:14px 0; border-block:1px solid var(--color-border-subtle); }
  .manifest-credits summary { padding:12px 0; color:var(--color-accent-text); cursor:pointer; font-weight:650; }
  .manifest-credits p { margin:8px 0; padding:8px 0; border-top:1px solid var(--color-border-subtle); color:var(--color-text-muted); font-size:.88rem; line-height:1.55; }
  .manifest-credits details summary { color:var(--color-text-primary); }
  :focus-visible { outline: 3px solid var(--color-state-focus); outline-offset: 3px; }
  @media (max-width: 560px) { .color-row { grid-template-columns: 1fr; } .setting-group, fieldset { padding: 15px; } }
</style>
