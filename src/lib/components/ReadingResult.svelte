<script lang="ts">
  import type { CyberpunkCardSkin } from '../appearance';
  import { contextLabel, t } from '../i18n';
  import type { CardCatalog, ContextLens, Locale, ReadingInterpretation, ReadingSnapshot, ResolvedAiInterpretation, SpreadDefinition } from '../reading-types';
  import CardPosition from './CardPosition.svelte';
  import { CYBERPUNK_DECK } from '../cyberpunk-art.svelte';
  import { artworkForCard, availableVisualDeck, visualDeckById, type CardFrameId, type VisualDeckIdentity } from '../visual-assets';

  let { locale, context, question, followUpContext = '', snapshot, spread, cardCatalog, result, showArtworkAuthors = false, showYumikoIdentity = true, selectedVisualDeckId, selectedCardFrameId = 'classic-antique', cyberpunkCardSkin = null, historical = false, experimentalAvailable = false, experimentalBusy = false, experimentalError = '', experimentalResult = null, onTryExperimental, onCancelExperimental, onRetry, onNewReading }: {
    locale: Locale;
    context: ContextLens;
    question: string;
    followUpContext?: string;
    snapshot: ReadingSnapshot;
    spread: SpreadDefinition;
    cardCatalog: CardCatalog;
    result: ReadingInterpretation;
    showArtworkAuthors?: boolean;
    showYumikoIdentity?: boolean;
    selectedVisualDeckId: string;
    selectedCardFrameId?: CardFrameId;
    cyberpunkCardSkin?: CyberpunkCardSkin | null;
    historical?: boolean;
    experimentalAvailable?: boolean;
    experimentalBusy?: boolean;
    experimentalError?: string;
    experimentalResult?: ResolvedAiInterpretation | null;
    onTryExperimental: () => void;
    onCancelExperimental: () => void;
    onRetry: () => void;
    onNewReading: () => void;
  } = $props();

  const supports = $derived(result.relationships.filter((item) => item.kindCode === 'supports' || item.kindCode === 'card_complement'));
  const tensions = $derived(result.relationships.filter((item) => ['challenges', 'contrasts', 'card_contrast'].includes(item.kindCode)));
  const otherConnections = $derived(result.relationships.filter((item) => !supports.includes(item) && !tensions.includes(item)));
  const formattedDate = $derived(new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }).format(new Date(snapshot.createdAtUtcUnixMs)));
  const layoutSlots = $derived(spread.layout?.positions ?? spread.positions.map((position, index) => ({ positionId: position.id, row: 0, column: index })));
  const layoutRows = $derived(spread.layout?.rows ?? 1);
  const layoutColumns = $derived(spread.layout?.columns ?? spread.positions.length);
  const cardsById = $derived(new Map(cardCatalog.cards.map((card) => [card.id, card])));
  const displayDeck = $derived.by((): VisualDeckIdentity | null => {
    if (historical) {
      if (!snapshot.visualDeck) return { id: 'heartspun_tarot', version: 1 };
      const savedDeck = availableVisualDeck(snapshot.visualDeck.id, snapshot.visualDeck.version, true);
      return savedDeck ? { id: savedDeck.id, version: savedDeck.version } : null;
    }
    const selected = visualDeckById(selectedVisualDeckId);
    return selected ? { id: selected.id, version: selected.version } : { id: 'heartspun_tarot', version: 1 };
  });
  const displayFrame = $derived(historical
    ? snapshot.visualDeck?.id === 'heartspun_cyberpunk' ? 'neon-cyberpunk' : 'classic-antique'
    : selectedCardFrameId);
</script>

<section class="reading-result" aria-labelledby="reading-title">
  <header class="reading-heading">
    <p class="eyebrow">{t(locale, 'readingReady')} · {formattedDate}{#if showYumikoIdentity} · {t(locale, 'yumikosReading')}{/if}</p>
    <h1 id="reading-title">{t(locale, 'readingReady')}</h1>
    <p class="summary"><strong>{t(locale, 'directAnswer')}</strong> {result.summary}</p>
    {#if result.spreadSynthesis}<p class="spread-synthesis"><strong>{t(locale, 'spreadSynthesis')}</strong> {result.spreadSynthesis}</p>{/if}
    {#if (experimentalAvailable || experimentalBusy || experimentalError || experimentalResult) && result.outcome === 'complete'}
      <section class="experimental-panel" aria-labelledby="experimental-title">
        <h2 id="experimental-title">{t(locale, 'aiExperimentalTitle')}</h2>
        <p>{t(locale, 'aiExperimentalNotice')}</p>
        {#if experimentalError}<p class="experimental-error" role="status">{experimentalError}</p>{/if}
        {#if experimentalResult}
          <div class="experimental-answer"><h3>{t(locale, 'aiExperimentalOutput')}</h3><p>{experimentalResult.answer}</p>
            {#if experimentalResult.references.length}<h3>{t(locale, 'aiExperimentalReferences')}</h3><ul>{#each experimentalResult.references as reference}<li>{reference.positionName} · {reference.cardName} · {reference.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}</li>{/each}</ul>{/if}
          </div>
        {/if}
        {#if experimentalBusy}<button class="quiet-button" type="button" onclick={onCancelExperimental}>{t(locale, 'aiExperimentalCancel')}</button>
        {:else}<button class="quiet-button" type="button" disabled={!experimentalAvailable} onclick={onTryExperimental}>{t(locale, 'aiExperimentalAction')}</button>{/if}
      </section>
    {/if}
    <div class="reading-facts">
      <div><span>{t(locale, 'originalQuestion')}</span><strong>{question}</strong></div>
      {#if followUpContext}<div><span>{t(locale, 'clarificationAnswer')}</span><strong>{followUpContext}</strong></div>{/if}
      <div><span>{t(locale, 'context')}</span><strong>{contextLabel(locale, context)}</strong></div>
      <div><span>{t(locale, 'spread')}</span><strong>{spread.name[locale] ?? ''} · v{spread.version}</strong></div>
    </div>
  </header>

  {#if result.notices.length}
    <section class="notices" aria-labelledby="safety-title"><h2 id="safety-title">{t(locale, 'safety')}</h2>{#each result.notices as notice}<p>{notice}</p>{/each}</section>
  {/if}

  {#if result.outcome === 'incomplete'}
    <div class="state-panel incomplete" role="status">
      <h2>{t(locale, 'incomplete')}</h2>
      <p>{result.summary}</p>
    </div>
    <section class="saved-draw" aria-label={t(locale, 'drawSaved')}>
      <h2>{t(locale, 'drawSaved')}</h2>
      <ol>{#each snapshot.drawnCards as drawn (drawn.positionId)}
        {@const position = spread.positions.find((item) => item.id === drawn.positionId)}
        {@const card = cardsById.get(drawn.cardId)}
        <li><strong>{position?.name[locale] ?? drawn.positionId}</strong><span>{card?.name[locale] ?? drawn.cardId}</span><small>{drawn.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}</small></li>
      {/each}</ol>
    </section>
  {:else if result.outcome === 'complete'}
    {#if result.observations.length}
      <section class="observations" aria-labelledby="observations-title"><h2 id="observations-title">{t(locale, 'observations')}</h2><ul>{#each result.observations as observation}<li>{observation.text}</li>{/each}</ul></section>
    {/if}
    <section class="layout-section" aria-labelledby="layout-title">
      <h2 id="layout-title">{t(locale, 'spreadMap')}</h2>
      <div class="layout-scroll"><div class="spread-layout" style={`grid-template-columns: repeat(${layoutColumns}, minmax(70px, 1fr)); grid-template-rows: repeat(${layoutRows}, minmax(64px, auto));`}>
        {#each layoutSlots as slot (slot.positionId)}
          {@const card = result.positions.find((item) => item.positionId === slot.positionId)}
          {@const position = spread.positions.find((item) => item.id === slot.positionId)}
          {#if card && position}<a class="layout-cell" href="#reading-position-{slot.positionId}" style={`grid-column: ${slot.column + 1}; grid-row: ${slot.row + 1};`}>
            <span>{card.positionIndex + 1}. {position.name[locale] ?? ''}</span><strong>{card.cardName}</strong><small>{card.orientation === 'upright' ? t(locale, 'orientationUpright') : t(locale, 'orientationReversed')}</small>
          </a>{/if}
        {/each}
      </div></div>
    </section>
    <div class="card-list">
      {#each result.positions as interpretation (interpretation.positionId)}
        {@const position = spread.positions.find((item) => item.id === interpretation.positionId)}
        {@const artwork = displayDeck ? artworkForCard(displayDeck, interpretation.cardId, displayFrame, cyberpunkCardSkin) : null}
        {#if position}<CardPosition locale={locale} card={interpretation} {position} {artwork} {showArtworkAuthors} visualFrame={displayFrame} unavailableMessage={t(locale, displayDeck?.id === CYBERPUNK_DECK ? 'cyberpunkCardUnsupported' : historical ? 'historicalDeckUnavailable' : 'assetUnavailable')} />{/if}
      {/each}
    </div>

    {#if result.relationships.length}
      <section class="relationship-section" aria-labelledby="relationships-title">
        <h2 id="relationships-title">{t(locale, 'relationships')}</h2>
        {#if supports.length}<h3>{t(locale, 'supporting')}</h3><ul>{#each supports as connection}<li><strong>{connection.relationshipKind}</strong> · {connection.fromPositionId} → {connection.toPositionId}<p>{connection.explanation}</p></li>{/each}</ul>{/if}
        {#if tensions.length}<h3>{t(locale, 'tensions')}</h3><ul>{#each tensions as connection}<li><strong>{connection.relationshipKind}</strong> · {connection.fromPositionId} → {connection.toPositionId}<p>{connection.explanation}</p></li>{/each}</ul>{/if}
        {#if otherConnections.length}<ul>{#each otherConnections as connection}<li><strong>{connection.relationshipKind}</strong> · {connection.fromPositionId} → {connection.toPositionId}<p>{connection.explanation}</p></li>{/each}</ul>{/if}
      </section>
    {:else}<p class="no-connections">{t(locale, 'noConnections')}</p>{/if}

    {#if result.practicalGuidance.length}<section class="guidance" aria-labelledby="guidance-title"><h2 id="guidance-title">{t(locale, 'advice')}</h2><p class="best-next-step"><strong>{t(locale, 'bestNextStep')}</strong> {result.practicalGuidance[0]}</p>{#if result.practicalGuidance.length > 1}<ul>{#each result.practicalGuidance.slice(1) as item}<li>{item}</li>{/each}</ul>{/if}</section>{/if}
    {#if result.followUpQuestions.length}<section class="guidance reflection-questions" aria-labelledby="reflection-title"><h2 id="reflection-title">{t(locale, 'reflection')}</h2><ul>{#each result.followUpQuestions as item}<li>{item}</li>{/each}</ul></section>{/if}
  {/if}

  <div class="actions">
    <button class="quiet-button" onclick={onNewReading}>{t(locale, 'newReading')}</button>
    {#if result.outcome === 'needs_clarification' || result.outcome === 'outside_tarot'}<button class="primary-button" onclick={onRetry}>{t(locale, 'retry')}</button>{/if}
  </div>
</section>

<style>
  .reading-result { width: min(100%, 900px); margin: 0 auto; padding: 28px 0 48px; }
  .reading-heading h1 { font-size: clamp(42px, 5vw, 62px); }
  .summary { max-width: 760px; color: var(--color-text-primary); font: 500 1.08rem/1.7 Inter, 'Segoe UI', system-ui, sans-serif; }
  .spread-synthesis { max-width: 760px; margin: 10px 0 0; color: var(--color-text-muted); font: 1rem/1.7 Inter, 'Segoe UI', system-ui, sans-serif; }
  .experimental-panel { max-width:760px; margin:16px 0 0; padding:14px 16px; border:1px solid var(--color-border-subtle); border-radius:12px; background:color-mix(in srgb,var(--color-surface-primary) 92%,var(--color-background)); }
  .experimental-panel h2,.experimental-panel h3 { margin:0 0 7px; color:var(--color-accent-text); font:600 .9rem/1.4 Inter,'Segoe UI',system-ui,sans-serif; }
  .experimental-panel p,.experimental-panel li { color:var(--color-text-muted); font: .9rem/1.6 Inter,'Segoe UI',system-ui,sans-serif; }
  .experimental-panel p { margin:0 0 10px; }
  .experimental-error { color:#d8877c !important; }
  .experimental-answer { margin-top:12px; padding-top:12px; border-top:1px solid var(--color-border-subtle); }
  .experimental-answer p { color:var(--color-text-primary); }
  .experimental-answer ul { margin:4px 0 10px; padding-left:20px; }
  .spread-synthesis strong { color: var(--color-accent-text); }
  .summary strong { display:block; margin-bottom:4px; color:var(--color-accent-text); font-size:.82rem; letter-spacing:.08em; text-transform:uppercase; }
  .reading-facts { display: grid; gap: 10px; margin: 23px 0 24px; padding: 17px; border: 1px solid var(--color-border-subtle); border-radius:14px; background: color-mix(in srgb,var(--color-surface-primary) 90%,var(--color-background)); }
  .reading-facts div { display: grid; grid-template-columns: 150px minmax(0,1fr); gap: 10px; }
  .reading-facts span { color: var(--color-accent-text); font-size: .78rem; letter-spacing: .08em; text-transform: uppercase; }
  .reading-facts strong { color: var(--color-text-primary); font: 1rem/1.6 Inter, 'Segoe UI', system-ui, sans-serif; overflow-wrap: anywhere; }
  h2 { margin: 24px 0 12px; color: var(--color-accent-text); font: 400 25px/1.2 Georgia, 'Times New Roman', serif; }
  h3 { margin: 17px 0 8px; color: var(--color-text-muted); font-size: 10px; letter-spacing: .12em; text-transform: uppercase; }
  .notices, .observations, .relationship-section, .guidance, .state-panel { margin: 16px 0; padding: 16px 18px; border: 1px solid var(--color-border-subtle); border-radius:14px; background: color-mix(in srgb,var(--color-surface-primary) 90%,var(--color-background)); }
  .notices { border-color: color-mix(in srgb,var(--color-status-error) 55%,var(--color-border-subtle)); }
  .notices p, .observations li, .relationship-section li, .guidance li, .state-panel p { color: var(--color-text-primary); font: 1rem/1.7 Inter, 'Segoe UI', system-ui, sans-serif; }
  .relationship-section ul, .guidance ul, .observations ul { margin: 0; padding-left: 19px; }
  .relationship-section li { margin: 9px 0; }
  .relationship-section li strong { color: var(--color-accent-text); }
  .relationship-section li p { margin: 5px 0; color: var(--color-text-muted); }
  .best-next-step { margin:0 0 12px; color:var(--color-text-primary); font:500 1rem/1.65 Inter,'Segoe UI',system-ui,sans-serif; }
  .best-next-step strong { color:var(--color-accent-text); }
  .card-list { display: grid; gap: 12px; }
  .layout-section { margin: 20px 0; }
  .layout-scroll { width: 100%; overflow-x: auto; padding: 2px; }
  .spread-layout { display: grid; gap: 7px; min-width: max-content; }
  .layout-cell { min-width: 70px; padding: 8px 6px; border: 1px solid var(--color-border-subtle); border-radius:9px; background: var(--color-surface-primary); color: var(--color-text-muted); text-decoration: none; display: flex; flex-direction: column; align-items: center; justify-content: center; gap: 4px; text-align: center; }
  .layout-cell:hover, .layout-cell:focus-visible { border-color: var(--color-accent-text); }
  .layout-cell span, .layout-cell small { font-size: 8px; line-height: 1.35; }
  .layout-cell strong { color: var(--color-text-primary); font: 400 11px/1.3 Georgia, 'Times New Roman', serif; }
  .no-connections { color: var(--color-text-muted); font-size: 11px; line-height: 1.6; }
  .incomplete { border-color: #c59c76; }
  .saved-draw { margin: 18px 0; padding: 16px 18px; border: 1px solid var(--color-border-subtle); border-radius:14px; background: color-mix(in srgb,var(--color-surface-primary) 90%,var(--color-background)); }
  .saved-draw ol { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: 8px 18px; margin: 0; padding-left: 24px; }
  .saved-draw li { padding-left: 4px; color: var(--color-accent-text); }
  .saved-draw strong, .saved-draw span, .saved-draw small { display: block; }
  .saved-draw strong { color: var(--color-text-muted); font-size: 10px; }
  .saved-draw span { color: var(--color-text-primary); font: 14px/1.4 Georgia, 'Times New Roman', serif; }
  .saved-draw small { color: var(--color-text-muted); font-size: 9px; }
  .actions { display: flex; justify-content: space-between; gap: 12px; margin-top: 18px; }
  .primary-button, .quiet-button { min-height: 43px; padding: 0 16px; cursor: pointer; }
  .primary-button { border: 1px solid var(--color-accent-primary); border-radius:10px; background: color-mix(in srgb,var(--color-accent-primary) 14%,var(--color-surface-primary)); color: var(--color-text-primary); }
  .quiet-button { border: 0; border-bottom: 1px solid var(--color-border-subtle); background: transparent; color: var(--color-text-muted); }
  @media (max-width: 540px) { .reading-facts div { grid-template-columns: 1fr; gap: 4px; } .saved-draw ol { grid-template-columns: 1fr; } .actions { flex-direction: column; } }
</style>
