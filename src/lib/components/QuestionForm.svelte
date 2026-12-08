<script lang="ts">
  import { contextLabel, t } from '../i18n';
  import type { ContextLens, Locale, QuestionAnalysis } from '../reading-types';

  let {
    locale,
    value,
    selectedContext,
    analysis,
    busy,
    error,
    clarification,
    followUpContext,
    onChange,
    onContextChange,
    onFollowUpChange,
    onSkipClarification,
    onSubmit,
  }: {
    locale: Locale;
    value: string;
    selectedContext: ContextLens | null;
    analysis: QuestionAnalysis | null;
    busy: boolean;
    error: string;
    clarification: string;
    followUpContext: string;
    onChange: (value: string) => void;
    onContextChange: (context: ContextLens | null) => void;
    onFollowUpChange: (value: string) => void;
    onSkipClarification: () => void;
    onSubmit: () => void;
  } = $props();

  const contexts: ContextLens[] = ['general', 'relationships', 'career', 'education', 'finances', 'personalDevelopment', 'decisions', 'goalsCompetition'];
</script>

<section class="question-step" aria-labelledby="question-title">
  <p class="eyebrow">{t(locale, 'reading')}</p>
  <h1 id="question-title">{t(locale, 'questionTitle')}</h1>
  <p class="intro">{t(locale, 'questionHint')}</p>

  {#if clarification}
    <div class="notice clarification" role="status">
      <strong>{t(locale, 'clarification')}</strong>
      <p>{clarification}</p>
    </div>
  {/if}

  <form onsubmit={(event) => { event.preventDefault(); onSubmit(); }}>
    <label for="reading-question">{t(locale, 'originalQuestion')}</label>
    <textarea
      id="reading-question"
      maxlength="4096"
      rows="4"
      placeholder={t(locale, 'questionPlaceholder')}
      value={value}
      oninput={(event) => onChange(event.currentTarget.value)}
      disabled={busy}
      required
    ></textarea>
    {#if clarification}
      <label for="clarification-answer">{t(locale, 'clarificationAnswer')}</label>
      <textarea
        id="clarification-answer"
        maxlength="2048"
        rows="3"
        placeholder={t(locale, 'clarificationAnswerHint')}
        value={followUpContext}
        oninput={(event) => onFollowUpChange(event.currentTarget.value)}
        disabled={busy}
      ></textarea>
    {/if}
    <div class="field-meta"><span>{value.length} / 4096</span><span>{t(locale, 'contextHint')}</span></div>

    <label for="context-lens">{t(locale, 'context')}</label>
    <select
      id="context-lens"
      value={selectedContext ?? ''}
      onchange={(event) => onContextChange(event.currentTarget.value ? event.currentTarget.value as ContextLens : null)}
      disabled={busy}
    >
      <option value="">{analysis ? `${t(locale, 'automaticContext')} · ${contextLabel(locale, analysis.contextLens)}` : t(locale, 'automaticContext')}</option>
      {#each contexts as context}
        <option value={context}>{contextLabel(locale, context)}</option>
      {/each}
    </select>

    {#if error}<p class="error-text" role="alert">{error}</p>{/if}
    <button class="primary-button" type="submit" disabled={busy || !value.trim()}>
      {busy ? t(locale, 'analyzing') : t(locale, 'analyze')} <span aria-hidden="true">↗</span>
    </button>
    {#if clarification && analysis?.state === 'needs_clarification'}
      <button class="skip-button" type="button" onclick={onSkipClarification} disabled={busy || !value.trim()}>
        {t(locale, 'skipClarification')}
      </button>
    {/if}
  </form>
</section>

<style>
  .question-step { width: min(100%, 660px); margin: 0 auto; padding: 36px 0 45px; }
  .question-step h1 { font-size: clamp(42px, 5vw, 62px); line-height: 1; }
  form { display: grid; gap: 11px; margin-top: 28px; }
  label { margin-top: 12px; color: var(--brass); font-size: 10px; letter-spacing: .12em; text-transform: uppercase; }
  textarea, select { width: 100%; border: 1px solid var(--line); border-radius: 2px; padding: 14px; background: #171c17; color: var(--ink); font: 15px/1.65 Georgia, 'Times New Roman', serif; }
  textarea { resize: vertical; min-height: 104px; }
  textarea::placeholder { color: #838778; }
  textarea:focus-visible, select:focus-visible { outline: 2px solid var(--brass); outline-offset: 2px; }
  .field-meta { display: flex; justify-content: space-between; gap: 12px; color: var(--dim); font-size: 10px; line-height: 1.5; }
  .field-meta span:last-child { text-align: right; }
  .primary-button { margin-top: 12px; width: fit-content; min-height: 45px; padding: 0 18px; border: 1px solid var(--brass); background: rgba(194,165,106,.12); color: var(--ink); cursor: pointer; }
  .primary-button:hover:not(:disabled) { background: rgba(194,165,106,.23); }
  .primary-button:disabled { opacity: .55; cursor: wait; }
  .primary-button span { margin-left: 12px; color: var(--brass); }
  .skip-button { width: fit-content; min-height: 38px; padding: 0 4px; border: 0; border-bottom: 1px solid var(--line); background: transparent; color: var(--muted); cursor: pointer; text-align: left; }
  .skip-button:hover:not(:disabled) { color: var(--ink); border-color: var(--brass); }
  .skip-button:disabled { opacity: .55; cursor: wait; }
  .notice { margin-top: 20px; padding: 16px 18px; border-left: 2px solid var(--brass); background: rgba(194,165,106,.07); color: var(--ink); }
  .notice p { margin: 7px 0 0; color: var(--muted); line-height: 1.6; }
  .error-text { color: #e4a39a; font-size: 13px; }
  @media (max-width: 660px) { .question-step { padding-top: 24px; } .field-meta { display: grid; } .field-meta span:last-child { text-align: left; } }
</style>
