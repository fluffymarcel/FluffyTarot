<script lang="ts">
  import { contextLabel, difficultyLabel, recommendationReason, t } from '../i18n';
  import type { ContextLens, Locale, QuestionAnalysis, SpreadCatalog, SpreadDefinition, SpreadRecommendation } from '../reading-types';

  let {
    locale,
    catalog,
    analysis,
    recommendations,
    selectedContext,
    selectedSpreadId,
    busy,
    onContextChange,
    onSelect,
    onContinue,
    onBack,
  }: {
    locale: Locale;
    catalog: SpreadCatalog;
    analysis: QuestionAnalysis;
    recommendations: SpreadRecommendation[];
    selectedContext: ContextLens | null;
    selectedSpreadId: string;
    busy: boolean;
    onContextChange: (context: ContextLens | null) => void;
    onSelect: (spreadId: string) => void;
    onContinue: () => void;
    onBack: () => void;
  } = $props();

  const contexts: ContextLens[] = ['general', 'relationships', 'career', 'education', 'finances', 'personalDevelopment', 'decisions', 'goalsCompetition'];
  const selectedSpread = $derived(catalog.spreads.find((spread) => spread.id === selectedSpreadId) ?? null);
  const ranked = $derived(new Map(recommendations.map((recommendation) => [recommendation.spreadId, recommendation])));
  function text(value: { en?: string; ru?: string; uk?: string }): string { return value[locale] ?? '—'; }
  function complexity(value: string): string { return difficultyLabel(locale, value as SpreadDefinition['metadata']['difficulty']); }
  function reasons(spread: SpreadDefinition): string[] {
    return (ranked.get(spread.id)?.reasons ?? []).map((reason) => recommendationReason(locale, reason));
  }
</script>

<section class="selection-step" aria-labelledby="spread-title">
  <p class="eyebrow">{t(locale, 'reading')}</p>
  <h1 id="spread-title">{t(locale, 'chooseSpread')}</h1>
  <p class="intro">{t(locale, 'chooseSpreadHint')}</p>

  <div class="context-row">
    <label for="spread-context">{t(locale, 'context')}</label>
    <select id="spread-context" value={selectedContext ?? ''} onchange={(event) => onContextChange(event.currentTarget.value ? event.currentTarget.value as ContextLens : null)} disabled={busy}>
      <option value="">{`${t(locale, 'automaticContext')} · ${contextLabel(locale, analysis.contextLens)}`}</option>
      {#each contexts as context}<option value={context}>{contextLabel(locale, context)}</option>{/each}
    </select>
    <p>{t(locale, 'contextHint')}</p>
  </div>

  {#if recommendations.length === 0}
    <p class="empty-recommendation" role="status">{t(locale, 'noRecommendations')}</p>
  {/if}

  <div class="spread-list" aria-label={t(locale, 'chooseSpread')}>
    {#each catalog.spreads as spread (spread.id)}
      {@const matchingReasons = reasons(spread)}
      <button class:selected={selectedSpreadId === spread.id} class="spread-option" onclick={() => onSelect(spread.id)} aria-pressed={selectedSpreadId === spread.id} disabled={busy}>
        <span class="selection-mark" aria-hidden="true">✓</span>
        <span class="spread-option-top">
          <strong>{text(spread.name)}</strong>
          {#if matchingReasons.length}<span class="recommended">{t(locale, 'recommended')}</span>{/if}
        </span>
        {#if spread.layout}<span class="spread-preview" aria-hidden="true" style={`grid-template-columns: repeat(${spread.layout.columns}, minmax(0,1fr)); grid-template-rows: repeat(${spread.layout.rows}, minmax(0,1fr));`}>{#each spread.layout.positions as slot}<span style={`grid-column:${slot.column + 1};grid-row:${slot.row + 1};`}></span>{/each}</span>{/if}
        <span class="spread-summary">{text(spread.metadata.purpose)}</span>
        <span class="spread-meta">{spread.cardCount} {t(locale, 'cards')} · {spread.metadata.estimatedMinutes} {t(locale, 'minutes')} · {complexity(spread.metadata.difficulty)}</span>
        {#if matchingReasons.length}<span class="reason-list">{matchingReasons.join(' · ')}</span>{/if}
      </button>
    {/each}
  </div>

  {#if selectedSpread}
    <article class="spread-detail" aria-live="polite">
      <div class="detail-heading"><div><p class="eyebrow">{t(locale, 'spread')} · v{selectedSpread.version}</p><h2>{text(selectedSpread.name)}</h2></div><span>{selectedSpread.cardCount} {t(locale, 'cards')}</span></div>
      <p class="detail-copy">{text(selectedSpread.metadata.description)}</p>
      <p class="detail-copy purpose">{text(selectedSpread.metadata.purpose)}</p>
      <h3>{t(locale, 'positions')}</h3>
      <ol class="position-list">
        {#each selectedSpread.positions as position}
          <li>
            <strong>{text(position.name)}</strong>
            <span>{text(position.description)}</span>
            <small>{text(position.interpretationGuidance)}</small>
          </li>
        {/each}
      </ol>
    </article>
  {/if}

  <div class="actions">
    <button class="quiet-button" onclick={onBack}>{t(locale, 'editQuestion')}</button>
    <button class="primary-button" onclick={onContinue} disabled={!selectedSpread || busy}>{busy ? t(locale, 'analyzing') : t(locale, 'continue')} <span aria-hidden="true">↗</span></button>
  </div>
</section>

<style>
  .selection-step { width: min(100%, 920px); margin: 0 auto; padding: 22px 0 42px; }
  h1 { margin-block: 10px; font-size: clamp(2rem, 3.3vw, 2.8rem); }
  .context-row { margin: 20px 0 16px; padding: 15px 17px; border: 1px solid var(--color-border-subtle); border-radius: 14px; background: var(--color-surface-secondary); }
  label { display: block; margin-bottom: 8px; color: var(--color-accent-text); font-size: 10px; letter-spacing: .12em; text-transform: uppercase; }
  select { width: 100%; min-height: 44px; padding: 9px 11px; border: 1px solid var(--color-input-border); border-radius: 9px; background: var(--color-input-background); color: var(--color-input-text); }
  .context-row p { margin: 8px 0 0; color: var(--color-text-muted); font-size: .92rem; }
  .spread-list { display: grid; grid-template-columns: repeat(auto-fit,minmax(min(100%,330px),1fr)); gap: 12px; }
  .spread-option { position: relative; display: grid; grid-template-columns: 62px minmax(0,1fr); grid-template-areas: 'preview title' 'preview summary' 'preview meta' 'preview reason'; align-content: center; align-items: center; gap: 5px 14px; min-height: 142px; padding: 17px; border: 1px solid var(--color-border-subtle); border-radius: 16px; background: color-mix(in srgb, var(--color-surface-primary) 94%, transparent); color: var(--color-text-primary); box-shadow: 0 5px 16px rgb(36 30 66 / 5%); text-align: left; cursor: pointer; transition: transform 160ms ease, border-color 160ms ease, background-color 160ms ease, box-shadow 160ms ease; }
  .spread-option:hover:not(:disabled) { transform: translateY(-2px); border-color: color-mix(in srgb,var(--color-accent-primary) 60%,var(--color-border-subtle)); box-shadow: 0 11px 24px rgb(45 38 78 / 11%); }
  .spread-option:active:not(:disabled) { transform: translateY(0) scale(.99); }
  .spread-option.selected { border-color: var(--color-accent-primary); background: color-mix(in srgb,var(--color-accent-primary) 13%,var(--color-surface-primary)); box-shadow: 0 0 0 2px color-mix(in srgb,var(--accent) 35%,transparent), 0 12px 25px rgb(45 38 78 / 10%); }
  .spread-option:disabled { opacity: .62; cursor: progress; }
  .spread-option-top { grid-area: title; display: flex; justify-content: space-between; align-items: center; gap: 8px; padding-right: 26px; }
  .spread-option-top strong { font-size: 1.08rem; line-height: 1.3; }
  .selection-mark { position: absolute; top: 12px; right: 12px; display: grid; place-items: center; width: 22px; height: 22px; border: 1px solid var(--color-border-subtle); border-radius: 50%; color: transparent; font-size: 13px; transition: background-color 180ms ease, color 180ms ease, transform 180ms ease; }
  .selected .selection-mark { transform: scale(1.06); border-color: var(--color-accent-primary); background: var(--color-accent-primary); color: var(--color-text-inverse); }
  .spread-preview { grid-area: preview; display: grid; width: 58px; height: 82px; gap: 3px; justify-self: center; align-self: center; padding: 5px; border: 1px solid var(--color-border-subtle); border-radius: 8px; background: color-mix(in srgb,var(--color-surface-primary) 76%,var(--color-background)); }
  .spread-preview > span { min-width: 0; min-height: 0; border: 1px solid color-mix(in srgb,var(--color-accent-primary) 65%,var(--color-border-subtle)); border-radius: 3px; background: color-mix(in srgb,var(--color-accent-primary) 16%,var(--color-surface-primary)); }
  .recommended { flex: none; padding: 4px 7px; border: 1px solid color-mix(in srgb,var(--color-accent-primary) 35%,var(--color-border-subtle)); border-radius: 999px; background: color-mix(in srgb,var(--color-accent-primary) 9%,var(--color-surface-primary)); color: var(--color-accent-text); font: 600 .76rem/1.2 Inter, 'Segoe UI', system-ui, sans-serif; text-align: right; }
  .spread-summary, .detail-copy { grid-area: summary; color: var(--color-text-muted); font: 400 1rem/1.45 Inter, 'Segoe UI', system-ui, sans-serif; }
  .spread-meta, .reason-list { grid-area: meta; color: var(--color-text-muted); font-size: .9rem; line-height: 1.4; }
  .reason-list { grid-area: reason; color: var(--color-accent-text); }
  .empty-recommendation { padding: 12px; color: var(--color-text-muted); border-left: 2px solid var(--color-accent-primary); border-radius: 0 8px 8px 0; background: color-mix(in srgb,var(--color-accent-primary) 5%,var(--color-surface-primary)); line-height: 1.6; }
  .spread-detail { margin-top: 20px; padding: 19px; border: 1px solid var(--color-border-subtle); border-radius: 16px; background: color-mix(in srgb,var(--color-surface-primary) 94%,transparent); }
  .detail-heading { display: flex; justify-content: space-between; gap: 12px; align-items: flex-start; }
  .detail-heading h2 { margin: 8px 0 12px; font: 500 1.6rem/1.25 'Cinzel Decorative', Georgia, serif; }
  .detail-heading > span { color: var(--color-accent-text); font-size: .92rem; white-space: nowrap; }
  .purpose { color: var(--color-text-primary); }
  h3 { margin: 18px 0 10px; color: var(--color-accent-text); font-size: 10px; letter-spacing: .12em; text-transform: uppercase; }
  .position-list { display: grid; grid-template-columns: repeat(2,minmax(0,1fr)); gap: 10px 18px; padding-left: 23px; }
  .position-list li { padding: 10px 12px 10px 4px; border-bottom: 1px solid var(--color-border-subtle); color: var(--color-accent-text); }
  .position-list strong, .position-list span, .position-list small { display: block; }
  .position-list strong { color: var(--color-text-primary); font-size: .98rem; }
  .position-list span, .position-list small { margin-top: 4px; color: var(--color-text-muted); font-size: .92rem; line-height: 1.5; }
  .position-list small { color: var(--color-text-muted); }
  .actions { display: flex; justify-content: space-between; gap: 12px; margin-top: 22px; }
  .primary-button, .quiet-button { min-height: 43px; padding: 0 16px; cursor: pointer; }
  .primary-button { border: 1px solid var(--color-accent-primary); border-radius: 11px; background: var(--color-accent-primary); color: var(--color-text-inverse); }
  .primary-button:disabled { opacity: .5; cursor: not-allowed; }
  .primary-button span { margin-left: 10px; }
  .quiet-button { border: 0; border-bottom: 1px solid var(--color-border-subtle); background: transparent; color: var(--color-text-muted); }
  @media (prefers-reduced-motion: reduce) { .spread-option, .selection-mark { transition: none; } }
  @media (max-width: 660px) { .spread-list, .position-list { grid-template-columns: 1fr; } .actions { align-items: stretch; flex-direction: column-reverse; } }
</style>
