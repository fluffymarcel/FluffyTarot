<script lang="ts">
  import type { CyberpunkCardSkin } from '../appearance';
  import { onDestroy } from 'svelte';
  import { contextLabel, t } from '../i18n';
  import { invoke, ReadingApiError } from '../tauri';
  import type {
    CardCatalog, ContextLens, Locale, QuestionAnalysis, ReadingInterpretation, ReadingSessionView, ResolvedAiInterpretation,
    SpreadCatalog, SpreadRecommendation,
  } from '../reading-types';
  import QuestionForm from './QuestionForm.svelte';
  import ReadingResult from './ReadingResult.svelte';
  import SpreadChooser from './SpreadChooser.svelte';
  import YumikoCompanion from './YumikoCompanion.svelte';
  import type { CardFrameId } from '../visual-assets';
  import type { YumikoStyle } from '../yumiko-animation';
  import { yumikoAi } from '../yumiko-ai.svelte';

  let { active, locale, selectedVisualDeckId = 'heartspun_tarot', frameId = 'classic-antique', cyberpunkCardSkin = null, restoreReadingId = null, newReadingToken = 0,
    showArtworkAuthors = false, showYumikoIdentity = true, mascotStyle, onReturnHistory }: {
    active: boolean;
    locale: Locale;
    selectedVisualDeckId?: string;
    frameId?: CardFrameId;
    cyberpunkCardSkin?: CyberpunkCardSkin | null;
    restoreReadingId?: { id: string; nonce: number; question?: string; spreadName?: string } | null;
    newReadingToken?: number;
    showArtworkAuthors?: boolean;
    showYumikoIdentity?: boolean;
    mascotStyle?: YumikoStyle;
    onReturnHistory: () => void;
  } = $props();

  type Stage = 'loading' | 'question' | 'analyzing' | 'clarification' | 'outside' | 'selection' | 'confirmation' | 'drawing' | 'interpreting' | 'reading' | 'failed-draw' | 'failed-save' | 'failed-restore' | 'failed-interpretation' | 'failed-reservation' | 'unavailable';
  let stage = $state<Stage>('loading');
  let catalog = $state<SpreadCatalog | null>(null);
  let cardCatalog = $state<CardCatalog | null>(null);
  let analysis = $state<QuestionAnalysis | null>(null);
  let recommendations = $state<SpreadRecommendation[]>([]);
  let question = $state('');
  let followUpContext = $state('');
  let selectedContext = $state<ContextLens | null>(null);
  let selectedSpreadId = $state('');
  let session = $state<ReadingSessionView | null>(null);
  let result = $state<ReadingInterpretation | null>(null);
  let experimentalResult = $state<ResolvedAiInterpretation | null>(null);
  let experimentalError = $state('');
  let experimentalBusy = $state(false);
  let experimentalInFlight = $state(false);
  let experimentalCancelRequest: Promise<void> | null = null;
  let experimentalOperationId: string | null = null;
  let experimentalAvailable = $state(false);
  let experimentalCancelled = false;
  let experimentalRun = 0;
  let errorMessage = $state('');
  let restoreError = $state.raw<{ cause: unknown } | null>(null);
  let clarification = $state('');
  let busy = $state(false);
  let lastRestoredId = '';
  let historyRestoreRun = 0;
  let isHistorical = $state(false);
  let failedReadingId = $state('');
  let storageUnavailable = $state(false);
  let storageFailure = $state<ReadingApiError | null>(null);
  let lastNewReadingToken = $state<number | null>(null);
  let reviewCandidate = $state<string>();
  let reviewReadingId = $state<string>();
  let pendingInterpretation = $state<symbol>();
  const reviewedReadings = new Set<string>();

  $effect(() => {
    if (!active || !mascotStyle) clearReadingAnimation();
  });

  function clearReadingAnimation(): void {
    reviewCandidate = undefined;
    reviewReadingId = undefined;
    pendingInterpretation = undefined;
  }

  $effect(() => {
    if (!active || !yumikoAi.yumikoAiEnabled) {
      experimentalAvailable = false;
      return;
    }
    let disposed = false;
    let timer: number | undefined;
    async function refreshAssets() {
      try {
        const status = await invoke<{ service: { state: string } | null }>('get_local_ai_status');
        if (disposed) return;
        experimentalAvailable = ['ready', 'degraded'].includes(status.service?.state ?? '');
        timer = window.setTimeout(refreshAssets, 1500);
      } catch { if (!disposed) experimentalAvailable = false; }
    }
    void refreshAssets();
    return () => { disposed = true; window.clearTimeout(timer); };
  });

  $effect(() => {
    if (!yumikoAi.yumikoAiEnabled) {
      experimentalRun++;
      experimentalResult = null;
      experimentalError = '';
      experimentalBusy = false;
    }
  });

  let catalogsRequested = false;
  $effect(() => {
    if (!active || catalogsRequested) return;
    catalogsRequested = true;
    void invoke<void>('get_history_storage_status').catch((cause:unknown) => { storageUnavailable = true; if(cause instanceof ReadingApiError)storageFailure=cause; });
    void Promise.all([
      invoke<SpreadCatalog>('get_spread_catalog'),
      invoke<CardCatalog>('get_card_catalog'),
    ])
      .then(([spreads, cards]) => { catalog = spreads; cardCatalog = cards; if (!session) stage = 'question'; })
      .catch((error: unknown) => { errorMessage = localError(error); stage = 'unavailable'; });
  });

  $effect(() => {
    const token=newReadingToken;
    if(lastNewReadingToken===null){lastNewReadingToken=token;return;}
    if(token!==lastNewReadingToken){lastNewReadingToken=token;newReading();}
  });

  $effect(() => {
    const id = restoreReadingId;
    if (id && catalog && cardCatalog && `${id.id}:${id.nonce}` !== lastRestoredId) { lastRestoredId = `${id.id}:${id.nonce}`; void openHistoricalReading(id.id); }
  });

  async function openHistoricalReading(readingId: string): Promise<void> {
    const restore = ++historyRestoreRun;
    restoreError = null;
    const previous = session && result ? { session, result, historical: isHistorical } : null;
    invalidateExperimental();
    experimentalResult = null; experimentalError = '';
    clearReadingAnimation();
    busy = true; stage = 'loading'; errorMessage = ''; failedReadingId = readingId;
    try {
      const restored = await invoke<ReadingSessionView>('restore_reading_state', { requestId: readingId });
      if (restore !== historyRestoreRun) return;
      const savedResult = await invoke<ReadingInterpretation>('interpret_snapshot', { requestId: restored.requestId, snapshot: restored.snapshot, locale });
      if (restore !== historyRestoreRun) return;
      session = restored; result = savedResult; isHistorical = true;
      analysis = restored.analysis; question = restored.analysis.originalQuestion;
      followUpContext = restored.analysis.followUpContext ?? '';
      selectedContext = restored.analysis.contextLens; selectedSpreadId = restored.snapshot.spreadId; requestId = restored.requestId;
      stage = 'reading';
    } catch (error: unknown) {
      if (restore !== historyRestoreRun) return;
      restoreError = { cause: error };
      errorMessage = localError(error);
      if (previous) {
        session = previous.session; result = previous.result; isHistorical = previous.historical;
        stage = 'reading';
      } else {
        stage = 'failed-restore';
      }
    } finally { if (restore === historyRestoreRun) busy = false; }
  }

  $effect(() => {
    if (restoreError) errorMessage = localError(restoreError.cause);
  });

  onDestroy(() => {
    historyRestoreRun++;
    invalidateExperimental();
    clearReadingAnimation();
  });

  function localError(error: unknown): string {
    return error instanceof ReadingApiError ? error.localized(locale) : t(locale, 'genericError');
  }

  function updateQuestion(value: string): void {
    question = value;
    followUpContext = '';
    analysis = null;
    recommendations = [];
    clarification = '';
    errorMessage = '';
  }

  function currentContext(): ContextLens | null { return selectedContext; }

  async function analyzeAndRecommend(fromSelection = false, skipClarification = analysis?.clarificationSkipped ?? false): Promise<void> {
    if (!question.trim() || busy) return;
    busy = true;
    errorMessage = '';
    if (fromSelection) {
      recommendations = [];
      selectedSpreadId = '';
    }
    clarification = '';
    if (!fromSelection) stage = 'analyzing';
    try {
      const nextAnalysis = await invoke<QuestionAnalysis>('analyze_question', {
        question,
        followUpContext: followUpContext.trim() || null,
        locale,
        selectedContext: currentContext(),
        skipClarification,
      });
      analysis = nextAnalysis;
      if (nextAnalysis.state === 'needs_clarification') {
        clarification = nextAnalysis.clarification?.[locale] ?? t(locale, 'clarification');
        stage = 'clarification';
        return;
      }
      if (nextAnalysis.state === 'outside_tarot') {
        clarification = nextAnalysis.clarification?.[locale] ?? t(locale, 'genericError');
        stage = 'outside';
        return;
      }
      const selection = await invoke<{ analysis: QuestionAnalysis; recommendations: SpreadRecommendation[] }>('recommend_spreads', {
        question,
        followUpContext: followUpContext.trim() || null,
        locale,
        selectedContext: currentContext(),
        maximumCardCount: null,
        availableMinutes: null,
        preferredDifficulty: null,
        skipClarification,
      });
      analysis = selection.analysis;
      recommendations = selection.recommendations;
      const firstRecommended = recommendations[0]?.spreadId;
      selectedSpreadId = firstRecommended ?? catalog?.spreads[0]?.id ?? '';
      stage = 'selection';
    } catch (error: unknown) {
      errorMessage = localError(error);
      if (!fromSelection) stage = 'question';
    } finally {
      busy = false;
    }
  }

  async function changeContext(context: ContextLens | null): Promise<void> {
    selectedContext = context;
    if (session) return;
    if (stage === 'selection' && question.trim()) await analyzeAndRecommend(true);
  }

  function continueToConfirmation(): void {
    if (!catalog?.spreads.some((spread) => spread.id === selectedSpreadId) || busy) return;
    stage = 'confirmation';
    errorMessage = '';
  }

  async function drawOnce(): Promise<void> {
    if (!analysis || !catalog || !selectedSpreadId || busy || session) return;
    busy = true;
    errorMessage = '';
    stage = 'drawing';
    if (!requestId) {
      requestId = `reading-request-${crypto.randomUUID()}`;
    }
    reviewCandidate = active && mascotStyle ? requestId : undefined;
    try {
      const created = await invoke<ReadingSessionView>('create_reading', {
        requestId,
        question: analysis.originalQuestion,
        followUpContext: analysis.followUpContext ?? null,
        locale,
        selectedContext,
        spreadId: selectedSpreadId,
        selectedVisualDeckId,
        skipClarification: analysis.clarificationSkipped,
      });
      // Retain the authoritative result before interpretation begins. A failure
      // below leaves this exact snapshot available for retry.
      session = created;
      analysis = created.analysis;
      if (created.persistenceStatus !== 'saved') {
        errorMessage = created.saveError?.messages[locale] ?? t(locale, 'genericError');
        stage = 'failed-save';
        return;
      }
      stage = 'interpreting';
      await callInterpreter(created, true);
    } catch (error: unknown) {
      if (session) {
        errorMessage = localError(error);
        stage = 'failed-interpretation';
      } else {
        errorMessage = localError(error);
        stage = error instanceof ReadingApiError && error.code === 'reservation_unknown' ? 'failed-reservation' : 'failed-draw';
      }
    } finally {
      busy = false;
    }
  }

  async function retrySave(): Promise<void> {
    if (!session || busy) return;
    busy = true; errorMessage = '';
    try { session = await invoke<ReadingSessionView>('retry_save_reading', { requestId: session.requestId }); stage = 'interpreting'; await callInterpreter(session, true); }
    catch (error: unknown) { errorMessage = localError(error); stage = 'failed-save'; }
    finally { busy = false; }
  }

  let requestId = $state('');

  async function callInterpreter(reading: ReadingSessionView, createIfMissing = false, restore = historyRestoreRun): Promise<void> {
    const readingId = reading.snapshot.readingId;
    const isCurrentReading = () => restore === historyRestoreRun && session?.requestId === reading.requestId && session.snapshot.readingId === readingId;
    const isNewReading = active && mascotStyle && !isHistorical && requestId === reading.requestId
      && reviewCandidate === reading.requestId && isCurrentReading()
      && reading.persistenceStatus === 'saved' && !reviewedReadings.has(readingId);
    // Each interpretation attempt owns its animation, including retries of the same snapshot.
    const operation = isNewReading ? Symbol() : undefined;
    if (operation) pendingInterpretation = operation;
    try {
      const interpreted = await invoke<ReadingInterpretation>('interpret_snapshot', {
        requestId: reading.requestId,
        snapshot: reading.snapshot,
        locale,
        createIfMissing,
      });
      if (!isCurrentReading()) return;
      result = interpreted;
      experimentalResult = null;
      experimentalError = '';
      stage = 'reading';

      if (operation && pendingInterpretation === operation && active && mascotStyle && cardCatalog
        && !isHistorical && reviewCandidate === reading.requestId && interpreted.outcome === 'complete'
        && interpreted.readingId === readingId && !reviewedReadings.has(readingId)) {
        reviewedReadings.add(readingId);
        reviewReadingId = readingId;
      }
    } catch (error) {
      if (isCurrentReading()) throw error;
    } finally {
      if (operation && pendingInterpretation === operation) pendingInterpretation = undefined;
    }
  }

  async function tryExperimental(): Promise<void> {
    if (!yumikoAi.yumikoAiEnabled || !experimentalAvailable || !session || !result || experimentalInFlight || result.outcome !== 'complete') return;
    const run = ++experimentalRun;
    const consentGeneration = yumikoAi.generation;
    const readingId = session.snapshot.readingId;
    const requestedLocale = locale;
    const isCurrent = () => run === experimentalRun && active && yumikoAi.yumikoAiEnabled
      && consentGeneration === yumikoAi.generation && session?.snapshot.readingId === readingId && locale === requestedLocale;
    experimentalInFlight = true; experimentalCancelRequest = null;
    experimentalBusy = true; experimentalCancelled = false; experimentalError = ''; experimentalResult = null;
    try {
      const operationId = await invoke<string>('reserve_experimental_reading_interpretation');
      experimentalOperationId = operationId;
      if (!isCurrent() || experimentalCancelled) return;
      const generated = await invoke<ResolvedAiInterpretation>('run_experimental_reading_interpretation', {
        operationId,
        requestId: session!.requestId,
        snapshot: session!.snapshot,
        locale: requestedLocale,
      });
      if (isCurrent() && !experimentalCancelled && generated.readingId === readingId) experimentalResult = generated;
    } catch (error: unknown) {
      if (isCurrent() && !experimentalCancelled) experimentalError = error instanceof ReadingApiError ? error.localized(locale) : t(locale, 'aiExperimentalFailed');
    } finally {
      // Drain the cancellation request before allowing another inference.
      if (experimentalOperationId) {
        await invoke<void>('cancel_experimental_reading_interpretation', { operationId: experimentalOperationId }).catch(() => {});
      }
      if (experimentalCancelRequest) await experimentalCancelRequest;
      experimentalOperationId = null;
      experimentalInFlight = false;
      if (run === experimentalRun) {
        experimentalBusy = false;
        if (experimentalCancelled) experimentalError = '';
      }
    }
  }

  function invalidateExperimental(): void {
    if (experimentalBusy) cancelExperimental();
    experimentalRun++;
    experimentalBusy = false;
  }

  $effect(() => {
    if (!active && experimentalBusy) invalidateExperimental();
  });

  function cancelExperimental(): void {
    if (!experimentalBusy || experimentalCancelled) return;
    experimentalCancelled = true;
    if (experimentalOperationId) {
      experimentalCancelRequest = invoke<void>('cancel_experimental_reading_interpretation', { operationId: experimentalOperationId }).catch(() => {});
    }
  }

  async function interpretCurrent(restoreFirst: boolean): Promise<void> {
    if (!session || busy) return;
    const restore = ++historyRestoreRun;
    restoreError = null;
    const retryUnfinished = stage === 'failed-interpretation' && !isHistorical;
    busy = true;
    errorMessage = '';
    try {
      let reading = session;
      if (restoreFirst) {
        reviewReadingId = undefined;
        stage = 'interpreting';
        reading = await invoke<ReadingSessionView>('restore_reading_state', { requestId: session.requestId });
        if (restore !== historyRestoreRun) return;
        session = reading;
      }
      await callInterpreter(reading, retryUnfinished, restore);
    } catch (error: unknown) {
      if (restore !== historyRestoreRun) return;
      restoreError = { cause: error };
      errorMessage = localError(error);
      stage = 'failed-interpretation';
    } finally {
      if (restore === historyRestoreRun) busy = false;
    }
  }

  function newReading(): void {
    historyRestoreRun++;
    restoreError = null;
    clearReadingAnimation();
    invalidateExperimental();
    isHistorical = false;
    session = null;
    result = null;
    experimentalResult = null; experimentalError = ''; experimentalBusy = false;
    analysis = null;
    recommendations = [];
    question = '';
    followUpContext = '';
    selectedContext = null;
    selectedSpreadId = '';
    requestId = '';
    clarification = '';
    errorMessage = '';
    stage = catalog ? 'question' : 'loading';
  }

  const selectedSpread = $derived(session?.spread ?? catalog?.spreads.find((spread) => spread.id === selectedSpreadId) ?? null);
</script>

<div class="reading-flow" class:with-companion={mascotStyle && active}
  class:question-layout={stage === 'question' || stage === 'analyzing' || stage === 'clarification'}>
  {#if mascotStyle && active}
    <div class="reading-companion">
      <YumikoCompanion
      style={mascotStyle}
      label={t(locale, 'moveYumiko')}
      resetLabel={t(locale, 'resetYumikoPosition')}
      working={pendingInterpretation !== undefined}
      {reviewReadingId}
      />
    </div>
  {/if}
  <div class="reading-content">
  {#if storageUnavailable}<p class="flow-error" role="status">{storageFailure ? storageFailure.localized(locale) : t(locale,'storageUnavailable')}</p>{/if}
  {#if stage === 'loading'}
    <div class="status-panel"><span class="loading-mark" aria-hidden="true">✦</span><p>{t(locale, 'analyzing')}</p></div>
  {:else if stage === 'unavailable'}
    <div class="status-panel error-panel" role="alert"><h1>{t(locale, 'reading')}</h1><p>{errorMessage}</p></div>
  {:else if stage === 'question' || stage === 'analyzing' || stage === 'clarification'}
    <QuestionForm
      {locale}
      value={question}
      {selectedContext}
      {analysis}
      busy={busy || stage === 'analyzing'}
      error={errorMessage}
      {clarification}
      {followUpContext}
      onChange={updateQuestion}
      onFollowUpChange={(value) => (followUpContext = value)}
      onSkipClarification={() => void analyzeAndRecommend(false, true)}
      onContextChange={(context) => { selectedContext = context; }}
      onSubmit={() => void analyzeAndRecommend()}
    />
  {:else if stage === 'outside'}
    <section class="status-panel"><p class="eyebrow">{t(locale, 'reading')}</p><h1>{t(locale, 'clarification')}</h1><p>{clarification}</p><button class="quiet-button" onclick={() => (stage = 'question')}>{t(locale, 'editQuestion')}</button></section>
  {:else if stage === 'selection' && catalog && analysis}
    <SpreadChooser
      {locale}
      {catalog}
      {analysis}
      {recommendations}
      {selectedContext}
      {selectedSpreadId}
      {busy}
      onContextChange={(context) => void changeContext(context)}
      onSelect={(spreadId) => (selectedSpreadId = spreadId)}
      onContinue={continueToConfirmation}
      onBack={() => (stage = 'question')}
    />
    {#if errorMessage}<p class="flow-error" role="alert">{errorMessage}</p>{/if}
  {:else if stage === 'confirmation' && analysis && selectedSpread}
    <section class="confirmation-step" aria-labelledby="confirm-title">
      <p class="eyebrow">{t(locale, 'reading')}</p>
      <h1 id="confirm-title">{t(locale, 'confirmation')}</h1>
      <p class="intro">{t(locale, 'confirmationHint')}</p>
      <dl>
        <div><dt>{t(locale, 'originalQuestion')}</dt><dd>{analysis.originalQuestion}</dd></div>
        {#if analysis.followUpContext}<div><dt>{t(locale, 'clarificationAnswer')}</dt><dd>{analysis.followUpContext}</dd></div>{/if}
        <div><dt>{t(locale, 'context')}</dt><dd>{contextLabel(locale, analysis.contextLens)}</dd></div>
        <div><dt>{t(locale, 'spread')}</dt><dd>{selectedSpread.name[locale] ?? ''} · v{selectedSpread.version} · {selectedSpread.cardCount} {t(locale, 'cards')}</dd></div>
      </dl>
      {#if errorMessage}<p class="flow-error" role="alert">{errorMessage}</p>{/if}
      <div class="actions"><button class="quiet-button" onclick={() => (stage = 'selection')}>{t(locale, 'chooseSpread')}</button><button class="primary-button" disabled={busy||storageUnavailable} onclick={() => void drawOnce()}>{busy ? t(locale, 'drawing') : t(locale, 'beginDraw')} <span aria-hidden="true">✦</span></button></div>
    </section>
  {:else if stage === 'drawing' || stage === 'interpreting'}
    <div class="status-panel" role="status"><span class="loading-mark" aria-hidden="true">✦</span><h1>{t(locale, 'reading')}</h1><p>{stage === 'drawing' ? t(locale, 'drawing') : t(locale, 'interpreting')}</p></div>
  {:else if stage === 'failed-draw'}
    <section class="status-panel error-panel" role="alert"><h1>{t(locale, 'failedDraw')}</h1><p>{errorMessage}</p>{#if analysis}<p><strong>{t(locale, 'originalQuestion')}:</strong> {analysis.originalQuestion}</p>{/if}<div class="actions"><button class="quiet-button" onclick={() => (stage = 'question')}>{t(locale, 'editQuestion')}</button><button class="primary-button" onclick={() => void drawOnce()}>{t(locale, 'drawAgain')}</button></div></section>
  {:else if stage === 'failed-save' && session}
    <section class="status-panel error-panel" role="alert"><h1>{t(locale,'savePendingTitle')}</h1><p>{errorMessage}</p><p>{t(locale,'savePendingDetail')}</p><p><strong>{t(locale,'drawSaved')}:</strong> {session.snapshot.drawnCards.length} {t(locale,'cards')}</p><div class="actions"><button class="primary-button" disabled={busy} onclick={() => void retrySave()}>{t(locale,'retrySave')}</button></div></section>
  {:else if stage === 'failed-interpretation' && session}
    <section class="status-panel error-panel" role="alert"><h1>{t(locale, 'failedInterpretation')}</h1><p>{errorMessage || t(locale, 'failedInterpretation')}</p><p><strong>{t(locale, 'originalQuestion')}:</strong> {session.snapshot.originalQuestion}</p><p><strong>{t(locale, 'drawSaved')}:</strong> {session.snapshot.drawnCards.length} {t(locale, 'cards')}</p><div class="actions"><button class="quiet-button" onclick={newReading}>{t(locale, 'newReading')}</button><button class="primary-button" disabled={busy} onclick={() => void interpretCurrent(true)}>{busy ? t(locale, 'retrying') : t(locale, 'retry')}</button></div></section>
  {:else if stage === 'reading' && session && result && selectedSpread && cardCatalog}
    {#if errorMessage}<p class="flow-error" role="alert">{errorMessage}</p>{/if}
    <ReadingResult
      {locale}
      {showArtworkAuthors}
      {showYumikoIdentity}
      context={session.analysis.contextLens}
      question={session.analysis.originalQuestion}
      followUpContext={session.analysis.followUpContext ?? ''}
      snapshot={session.snapshot}
      spread={selectedSpread}
      {cardCatalog}
      {result}
      experimentalAvailable={yumikoAi.yumikoAiEnabled && experimentalAvailable && !experimentalInFlight}
      experimentalBusy={yumikoAi.yumikoAiEnabled && experimentalBusy}
      experimentalError={yumikoAi.yumikoAiEnabled ? experimentalError : ''}
      experimentalResult={yumikoAi.yumikoAiEnabled ? experimentalResult : null}
      {selectedVisualDeckId}
      selectedCardFrameId={frameId}
      {cyberpunkCardSkin}
      historical={isHistorical}
      onRetry={() => void interpretCurrent(true)}
      onTryExperimental={() => void tryExperimental()}
      onCancelExperimental={cancelExperimental}
      onNewReading={newReading}
    />
  {:else if stage === 'failed-restore'}
    <section class="status-panel error-panel" role="alert"><h1>{t(locale,'restoreFailedTitle')}</h1><p>{t(locale,'restoreFailedDetail')}</p><p>{errorMessage}</p>{#if restoreReadingId?.question}<p><strong>{t(locale,'originalQuestion')}:</strong> {restoreReadingId.question}</p>{/if}{#if restoreReadingId?.spreadName}<p><strong>{t(locale,'spread')}:</strong> {restoreReadingId.spreadName}</p>{/if}<p>{t(locale,'failedReadingId')}: {failedReadingId}</p><div class="actions"><button class="quiet-button" onclick={onReturnHistory}>{t(locale,'returnHistory')}</button></div></section>
  {:else if stage === 'failed-reservation'}
    <section class="status-panel error-panel" role="alert"><h1>{t(locale,'reservationUnknownTitle')}</h1><p>{errorMessage || t(locale,'reservationUnknownDetail')}</p><p>{t(locale,'failedReadingId')}: {requestId}</p><div class="actions"><button class="quiet-button" onclick={onReturnHistory}>{t(locale,'returnHistory')}</button><button class="primary-button" onclick={newReading}>{t(locale,'newReading')}</button></div></section>
  {/if}
  </div>
</div>

<style>
  .reading-flow { min-width: 0; min-height: 100%; color: var(--color-text-primary); }
  .reading-content, .reading-companion { min-width: 0; }
  .reading-companion { margin: 0 auto; width: min(100%, 660px); }
  .with-companion .reading-content { --question-top: .35rem; }
  @media (min-width: 1000px) {
    .question-layout.with-companion {
      display: grid;
      grid-template-columns: minmax(0, 1fr) minmax(220px, 26%);
      align-items: start;
      gap: var(--space-4);
    }
    .question-layout.with-companion .reading-content { grid-area: 1 / 1; }
    .question-layout.with-companion .reading-companion { grid-area: 1 / 2; }
  }
  .status-panel { width: min(100%, 620px); margin: auto; padding: 70px 0; text-align: center; }
  .status-panel h1 { font-size: clamp(38px, 5vw, 58px); }
  .status-panel p { color: var(--color-text-muted); line-height: 1.7; }
  .loading-mark { display: inline-block; color: var(--color-accent-text); font-size: 28px; }
  .error-panel { color: #e4a39a; }
  .flow-error { margin: 12px auto; color: #e4a39a; font-size: 12px; }
  .confirmation-step { width: min(100%, 680px); margin: auto; padding: 48px 0; }
  .confirmation-step h1 { font-size: clamp(42px,5vw,62px); }
  dl { margin: 28px 0; padding: 18px; border: 1px solid var(--color-border-subtle); background: rgba(14,18,14,.25); }
  dl div { display: grid; grid-template-columns: 150px minmax(0,1fr); gap: 12px; padding: 10px 0; border-bottom: 1px solid rgba(194,165,106,.1); }
  dl div:last-child { border: 0; }
  dt { color: var(--color-accent-text); font-size: 9px; letter-spacing: .1em; text-transform: uppercase; }
  dd { margin: 0; color: var(--color-text-primary); font: 14px/1.5 Georgia, 'Times New Roman', serif; }
  .actions { display: flex; justify-content: space-between; gap: 12px; }
  .primary-button, .quiet-button { min-height: 44px; padding: 0 16px; cursor: pointer; }
  .primary-button { border: 1px solid var(--color-accent-text); background: rgba(194,165,106,.12); color: var(--color-text-primary); }
  .primary-button:disabled { opacity: .5; cursor: wait; }
  .primary-button span { margin-left: 10px; color: var(--color-accent-text); }
  .quiet-button { border: 0; border-bottom: 1px solid var(--color-border-subtle); background: transparent; color: var(--color-text-muted); }
  @media (max-width: 540px) { dl div { grid-template-columns: 1fr; gap: 5px; } .actions { align-items: stretch; flex-direction: column; } }
</style>
