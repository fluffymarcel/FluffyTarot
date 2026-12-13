<script lang="ts">
  import type { CyberpunkCardSkin } from '../appearance';
  import { onMount } from 'svelte';
  import catalogJson from '../../../content/knowledge/rider_waite_smith.json';
  import { contextLabel, t } from '../i18n';
  import type { CardCatalog, ContextLens, Locale } from '../reading-types';
  import { invoke } from '../tauri';
  import { artworkForCard, visualDeckById, type CardFrameId, type VisualDeckIdentity } from '../visual-assets';
  import { CYBERPUNK_DECK, hasBuiltInCyberpunkImage } from '../cyberpunk-art.svelte';
  import AssetAttribution from './AssetAttribution.svelte';
  import CardFrame from './CardFrame.svelte';

  type Localized = Record<Locale, string>;
  type KnowledgeRecord = {
    cardId: string;
    identity: Localized;
    upright: { keywords: Record<Locale, string[]>; detailedMeaning: Localized };
    reversed: { keywords: Record<Locale, string[]>; detailedMeaning: Localized };
    visualSymbolism: { observed: Record<Locale, string[]>; interpretations: Record<Locale, string[]> };
    psychology: Localized;
    contexts: Record<ContextLens, { upright: Localized; reversed: Localized; reflection: Localized }>;
    relations: Array<{ targetCardId: string; kind: string; basis: Localized }>;
    sources: string[];
  };
  const records = (catalogJson.records as KnowledgeRecord[]);
  const recordById = new Map(records.map((record) => [record.cardId, record]));
  const contexts: ContextLens[] = ['general', 'relationships', 'career', 'education', 'finances', 'personalDevelopment', 'decisions', 'goalsCompetition'];
  let { locale, visualDeckId, frameId = 'classic-antique', cyberpunkCardSkin = null, showArtworkAuthors }: { locale: Locale; visualDeckId: VisualDeckIdentity['id']; frameId?: CardFrameId; cyberpunkCardSkin?: CyberpunkCardSkin | null; showArtworkAuthors: boolean } = $props();
  let catalog = $state<CardCatalog | null>(null);
  let selectedId = $state('major-00-the-fool');
  let query = $state('');
  let arcanaFilter = $state<'all' | 'major' | 'minor'>('all');
  let suitFilter = $state<'all' | 'wands' | 'cups' | 'swords' | 'pentacles'>('all');
  let context = $state<ContextLens>('general');
  let orientation = $state<'upright' | 'reversed'>('upright');
  let error = $state('');
  let viewerOpen = $state(false);
  let returnFocus: HTMLElement | null = null;
  let closeButton = $state<HTMLButtonElement>();
  let searchInput = $state<HTMLInputElement>();
  let bodyOverflow = '';
  const selectedRecord = $derived(recordById.get(selectedId) ?? null);
  const selectedCard = $derived(catalog?.cards.find((card) => card.id === selectedId) ?? null);
  const cyberpunk = $derived(visualDeckId === CYBERPUNK_DECK);
  const deckCards = $derived((catalog?.cards ?? []).filter((card) => !cyberpunk || hasBuiltInCyberpunkImage(card.id)));
  const visibleCards = $derived(deckCards.filter((card) => {
    const name = card.name[locale] ?? card.name.en ?? '';
    return (arcanaFilter === 'all' || card.arcana === arcanaFilter)
      && (suitFilter === 'all' || card.suit === suitFilter)
      && name.toLocaleLowerCase().includes(query.trim().toLocaleLowerCase());
  }));
  const selectedArtwork = $derived(artworkForCard({ id: visualDeckId, version: visualDeckById(visualDeckId)?.version ?? 0 }, selectedId, frameId, cyberpunkCardSkin));
  const selectedIndex = $derived(visibleCards.findIndex((card) => card.id === selectedId));
  const viewerKnowledge = $derived.by(() => selectedRecord);

  function openViewer(cardId: string, origin: HTMLElement): void {
    selectedId = cardId;
    orientation = 'upright';
    returnFocus = origin;
    bodyOverflow = document.body.style.overflow;
    document.body.style.overflow = 'hidden';
    viewerOpen = true;
    requestAnimationFrame(() => closeButton?.focus());
  }

  function closeViewer(): void {
    viewerOpen = false;
    document.body.style.overflow = bodyOverflow;
    requestAnimationFrame(() => (returnFocus?.isConnected ? returnFocus : searchInput)?.focus());
  }

  function stepViewer(delta: number): void {
    if (!visibleCards.length) return;
    const next = (selectedIndex + delta + visibleCards.length) % visibleCards.length;
    selectedId = visibleCards[next].id;
    orientation = 'upright';
  }

  function handleViewerKeys(event: KeyboardEvent): void {
    if (!viewerOpen) return;
    if (event.key === 'Escape') { event.preventDefault(); closeViewer(); }
    else if (event.key === 'ArrowLeft') { event.preventDefault(); stepViewer(-1); }
    else if (event.key === 'ArrowRight') { event.preventDefault(); stepViewer(1); }
    else if (event.key === 'Tab') {
      const dialog = document.querySelector<HTMLElement>('[data-card-viewer]');
      const focusable = dialog ? [...dialog.querySelectorAll<HTMLElement>('button:not(:disabled), a[href], select, input, [tabindex]:not([tabindex="-1"])')] : [];
      const first = focusable[0], last = focusable.at(-1);
      if (event.shiftKey && document.activeElement === first) { event.preventDefault(); last?.focus(); }
      else if (!event.shiftKey && document.activeElement === last) { event.preventDefault(); first?.focus(); }
    }
  }

  onMount(() => {
    void invoke<CardCatalog>('get_card_catalog').then((value) => {
      catalog = value;
      if (value.cards.length && !value.cards.some((card) => card.id === selectedId)) selectedId = value.cards[0].id;
    }).catch(() => { error = t(locale, 'genericError'); });
    return () => { document.body.style.overflow = bodyOverflow; };
  });
</script>

<svelte:window onkeydown={handleViewerKeys} />

<section class="cabinet" aria-labelledby="cabinet-title">
  <header class="cabinet-header"><div><p class="eyebrow">{t(locale, 'cabinet')}</p><h1 id="cabinet-title">{t(locale, cyberpunk ? 'cyberpunkCabinetTitle' : 'cabinetTitle')}</h1><p>{t(locale, cyberpunk ? 'cyberpunkCabinetIntro' : 'cabinetIntro')}</p></div><span class="count">{catalog ? deckCards.length : '—'} / {cyberpunk ? 38 : 78}</span></header>
  {#if error}<p role="alert" class="error">{error}</p>{/if}
  <div class="toolbar" aria-label={t(locale, 'cardList')}>
    <label class="search-label">{t(locale, 'searchCards')}<input bind:this={searchInput} type="search" bind:value={query} /></label>
    <label>{t(locale, 'arcana')}<select bind:value={arcanaFilter}><option value="all">{t(locale, 'allCards')}</option><option value="major">{t(locale, 'majorArcana')}</option><option value="minor">{t(locale, 'minorArcana')}</option></select></label>
    <label>{t(locale, 'suit')}<select bind:value={suitFilter}><option value="all">{t(locale, 'allSuits')}</option><option value="wands">{t(locale, 'wands')}</option><option value="cups">{t(locale, 'cups')}</option><option value="swords">{t(locale, 'swords')}</option><option value="pentacles">{t(locale, 'pentacles')}</option></select></label>
  </div>
  {#if !catalog}<p role="status">{t(locale, 'loadingCards')}</p>{:else}
    <div class="gallery-scroll">
      <div class="card-grid" role="list" aria-label={t(locale, 'cardList')}>
        {#each visibleCards as card (card.id)}
          {@const thumbnail = artworkForCard({ id: visualDeckId, version: visualDeckById(visualDeckId)?.version ?? 0 }, card.id, frameId, cyberpunkCardSkin)}
          <button class="card-tile" type="button" aria-label={`${card.name[locale] ?? card.name.en}, ${card.arcana === 'major' ? t(locale, 'majorArcana') : t(locale, card.suit ?? 'allSuits')}`} onclick={(event) => openViewer(card.id, event.currentTarget)}>
            <span class="thumbnail">{#if thumbnail}<CardFrame frame={thumbnail.frame} skin={thumbnail.skin} class="thumbnail-frame"><img src={thumbnail.url} alt="" loading="lazy" decoding="async" /></CardFrame>{:else}<span class="unavailable">{t(locale, 'assetUnavailable')}</span>{/if}</span>
            <span class="tile-title">{card.name[locale] ?? card.name.en}</span>
            <small>{card.arcana === 'major' ? t(locale, 'majorArcana') : t(locale, card.suit ?? 'allSuits')}</small>
          </button>
        {:else}<p>{t(locale, 'noCardsMatch')}</p>{/each}
      </div>
    </div>
  {/if}

  {#if viewerOpen && selectedRecord && selectedCard}
    <div class="viewer-backdrop" role="presentation" onclick={(event) => { if (event.target === event.currentTarget) closeViewer(); }}>
      <div class="viewer" data-card-viewer role="dialog" aria-modal="true" aria-labelledby="viewer-title" aria-describedby="viewer-summary">
        <header class="viewer-header"><div><h2 id="viewer-title">{selectedRecord.identity[locale]}</h2><p>{selectedCard.arcana === 'major' ? t(locale, 'majorArcana') : t(locale, selectedCard.suit ?? 'allSuits')} · {selectedRecord[orientation].keywords[locale].join(' · ')}</p></div>
          <div class="viewer-controls"><button type="button" aria-label={t(locale, 'previousCard')} onclick={() => stepViewer(-1)}>←</button><span>{selectedIndex + 1} / {visibleCards.length}</span><button type="button" aria-label={t(locale, 'nextCard')} onclick={() => stepViewer(1)}>→</button><button bind:this={closeButton} type="button" aria-label={t(locale, 'close')} onclick={closeViewer}>×</button></div>
        </header>
        <div class="viewer-body">
          <div class="viewer-art">{#if selectedArtwork}<AssetAttribution asset={selectedArtwork.asset} attribution={selectedArtwork.attribution} source={selectedArtwork.source} src={selectedArtwork.url} alt={selectedRecord.identity[locale]} {locale} {orientation} showAuthor={showArtworkAuthors} artworkTitle={selectedArtwork.asset?.title ?? selectedRecord.identity[locale]} frame={selectedArtwork.frame} skin={selectedArtwork.skin} />{:else}<div class="viewer-unavailable">{selectedRecord.identity[locale]}<small>{t(locale, 'assetUnavailable')}</small></div>{/if}</div>
          <div class="viewer-info" id="viewer-summary">
            <label>{t(locale, 'cardMeaning')}<select bind:value={orientation}><option value="upright">{t(locale, 'orientationUpright')}</option><option value="reversed">{t(locale, 'orientationReversed')}</option></select></label>
            <label>{t(locale, 'context')}<select bind:value={context}>{#each contexts as item}<option value={item}>{contextLabel(locale, item)}</option>{/each}</select></label>
            <section class="meaning"><h3>{t(locale, 'cardMeaning')} · {orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}</h3><p>{viewerKnowledge?.[orientation].detailedMeaning[locale]}</p></section>
            <section class="meaning"><h3>{contextLabel(locale, context)}</h3><p>{selectedRecord.contexts[context][orientation][locale]}</p><p><strong>{t(locale, 'reflection')}:</strong> {selectedRecord.contexts[context].reflection[locale]}</p></section>
            <details><summary>{t(locale, 'visual')}</summary><ul>{#each selectedRecord.visualSymbolism.observed[locale] as detail}<li>{detail}</li>{/each}</ul><p>{selectedRecord.psychology[locale]}</p></details>
            {#if selectedRecord.relations.length}<details><summary>{t(locale, 'relationships')}</summary><ul>{#each selectedRecord.relations as relation}<li><strong>{recordById.get(relation.targetCardId)?.identity[locale] ?? relation.targetCardId}</strong> · {relation.basis[locale]}</li>{/each}</ul></details>{/if}
            <p class="sources"><strong>{t(locale, 'knowledgeReferences')}:</strong> {selectedRecord.sources.join(' · ')}</p>
          </div>
        </div>
      </div>
    </div>
  {/if}
</section>

<style>
  .cabinet { width:min(100%,1600px); height:calc(100vh - 152px); min-height:360px; margin:auto; padding:12px 0 0; display:flex; flex-direction:column; overflow:hidden; }
  .cabinet-header { flex:none; display:flex; align-items:flex-end; justify-content:space-between; gap:16px; margin-bottom:10px; }.cabinet-header h1 { margin:4px 0; font-size:clamp(1.7rem,3vw,2.5rem); }.cabinet-header p:not(.eyebrow) { margin:4px 0 0; color:var(--color-text-muted); line-height:1.4; }.count { color:var(--color-accent-text); font-variant-numeric:tabular-nums; }
  .toolbar { flex:none; display:flex; align-items:end; flex-wrap:wrap; gap:10px; margin-bottom:10px; padding:10px; border:1px solid var(--color-border-subtle); border-radius:12px; background:color-mix(in srgb,var(--color-surface-primary) 94%,transparent); }.toolbar label { display:grid; gap:4px; min-width:130px; color:var(--color-text-muted); font-size:.8rem; }.toolbar .search-label { flex:1 1 260px; }
  input,select { min-width:0; min-height:38px; padding:6px 9px; border:1px solid var(--color-input-border); border-radius:8px; background:var(--color-input-background); color:var(--color-input-text); font:inherit; }
  .gallery-scroll { min-height:0; flex:1; overflow:auto; overscroll-behavior:contain; padding:4px 4px 18px; }.card-grid { display:grid; grid-template-columns:repeat(auto-fill,minmax(128px,1fr)); align-items:start; gap:12px; }
  .card-tile { min-width:0; display:grid; grid-template-rows:auto 2.8em 1.1em; gap:5px; padding:7px; border:1px solid var(--color-border-subtle); border-radius:12px; background:color-mix(in srgb,var(--color-surface-primary) 95%,transparent); color:var(--color-text-primary); text-align:left; cursor:pointer; transition:border-color .15s,transform .15s,box-shadow .15s; }.card-tile:hover { transform:translateY(-2px); border-color:var(--color-accent-primary); box-shadow:0 6px 18px #231b3620; }.card-tile:focus-visible { outline:3px solid var(--color-state-focus); outline-offset:2px; }
  .thumbnail { display:grid; place-items:center; width:100%; aspect-ratio:2/3; min-height:0; overflow:hidden; border-radius:7px; background:color-mix(in srgb,var(--color-background) 72%,#807c87); }.thumbnail :global(.thumbnail-frame) { width:100%; height:100%; }.thumbnail :global(.thumbnail-frame img) { display:block; width:100%; height:100%; object-fit:contain; object-position:center; }.unavailable { padding:8px; color:var(--color-text-muted); text-align:center; font-size:.75rem; }.tile-title { align-self:center; display:-webkit-box; overflow:hidden; line-clamp:2; -webkit-line-clamp:2; -webkit-box-orient:vertical; font-weight:650; line-height:1.3; }.card-tile small { align-self:start; overflow:hidden; color:var(--color-text-muted); text-overflow:ellipsis; white-space:nowrap; font-size:.74rem; }.error { color:var(--color-status-error); }
  .viewer-backdrop { position:fixed; z-index:1000; inset:0; display:grid; place-items:center; padding:3vh 2vw; background:#090811d9; backdrop-filter:blur(8px); }.viewer { width:96vw; height:94vh; max-width:1800px; overflow:hidden; display:flex; flex-direction:column; border:1px solid var(--color-border-subtle); border-radius:18px; background:var(--color-background); color:var(--color-text-primary); box-shadow:0 28px 90px #0008; }.viewer-header { flex:none; display:flex; align-items:center; justify-content:space-between; gap:14px; padding:10px 16px; border-bottom:1px solid var(--color-border-subtle); }.viewer-header h2 { margin:0; font:500 clamp(1.2rem,2vw,1.8rem)/1.2 'Cinzel Decorative',Georgia,serif; }.viewer-header p { margin:4px 0 0; color:var(--color-text-muted); font-size:.85rem; }.viewer-controls { display:flex; align-items:center; gap:8px; }.viewer-controls button { min-width:40px; min-height:40px; border:1px solid var(--color-control-border); border-radius:9px; background:var(--color-control-background); color:var(--color-control-text); font-size:1.2rem; cursor:pointer; }.viewer-body { display:grid; grid-template-columns:minmax(0,1.15fr) minmax(260px,.85fr); min-height:0; flex:1; gap:16px; padding:14px; }.viewer-art { min-width:0; min-height:0; display:flex; flex-direction:column; align-items:center; justify-content:center; overflow:auto; border-radius:12px; background:color-mix(in srgb,var(--color-surface-primary) 72%,#47444e); }.viewer-art :global(.credited-asset) { width:auto; height:auto; max-width:100%; max-height:100%; margin:0; display:flex; flex-direction:column; align-items:center; }.viewer-art :global(.image-frame) { width:auto; height:auto; max-width:100%; max-height:100%; display:grid; place-items:center; }.viewer-art :global(.image-frame img) { width:auto; height:auto; max-width:100%; max-height:calc(94vh - 130px); object-fit:contain; }.viewer-art :global(.details-panel) { width:min(100%,540px); max-height:18vh; overflow:auto; }.viewer-unavailable { display:grid; gap:10px; text-align:center; color:var(--color-text-muted); }.viewer-info { min-width:0; overflow:auto; padding:6px 10px 12px 2px; }.viewer-info label { display:grid; gap:5px; margin:0 0 10px; color:var(--color-text-muted); font-size:.85rem; }.meaning,details { padding-top:10px; border-top:1px solid var(--color-border-subtle); }.meaning h3,details summary { color:var(--color-accent-text); font-size:.95rem; }.meaning p,details p,details li { color:var(--color-text-primary); font:1rem/1.55 Inter,'Segoe UI',system-ui,sans-serif; }.sources { color:var(--color-text-muted)!important; overflow-wrap:anywhere; font-size:.78rem!important; }
  @media(min-width:1600px){.card-grid{grid-template-columns:repeat(auto-fill,minmax(148px,1fr));gap:14px}}
  @media(max-width:1100px){.viewer-body{grid-template-columns:minmax(0,1fr) minmax(220px,.8fr);gap:10px;padding:10px}.viewer-info{font-size:.92rem}.viewer-art :global(.image-frame img){max-height:calc(94vh - 90px)}}
  @media(max-width:720px){.cabinet{height:calc(100vh - 155px);min-height:360px}.card-grid{grid-template-columns:repeat(auto-fill,minmax(106px,1fr));gap:8px}.viewer-backdrop{padding:2vh 2vw}.viewer{width:96vw;height:96vh;border-radius:12px}.viewer-body{grid-template-columns:1fr;grid-template-rows:minmax(0,1.1fr) minmax(0,.9fr);gap:8px;padding:8px}.viewer-art :global(.image-frame img){max-height:calc(52vh - 85px)}.viewer-header{padding:8px 10px}.viewer-header p{max-width:44vw;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.viewer-controls{gap:4px}.viewer-controls button{min-width:34px;min-height:34px}}
  @media(max-width:420px){.card-grid{grid-template-columns:repeat(auto-fill,minmax(90px,1fr))}.toolbar{gap:6px}.toolbar label{min-width:100px}.viewer-controls span{display:none}}
</style>
