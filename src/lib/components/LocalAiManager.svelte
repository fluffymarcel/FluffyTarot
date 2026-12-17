<script lang="ts">
  import { onMount } from 'svelte';
  import { t } from '../i18n';
  import type { Locale } from '../reading-types';
  import { invoke } from '../tauri';
  import { assetAction } from '../ai-lifecycle';
  import { setYumikoAiEnabled, yumikoAi } from '../yumiko-ai.svelte';
  import ExternalLink from './ExternalLink.svelte';

  const diagnosticTitles = { hermit: 'aiCheckHermit', combination: 'aiCheckCombination', boundary: 'aiCheckBoundary' } as const;
  const diagnosticStates = {
    pending: 'aiCasePending', running: 'aiCaseRunning', response: 'aiCaseResponse', empty: 'aiCaseEmpty',
    controlTokens: 'aiCaseControlTokens', qualityFailed: 'aiCaseQualityFailed', technicalError: 'aiCaseTechnicalError', cancelled: 'aiCaseCancelled',
  } as const;
  type DiagnosticResult = {
    id: keyof typeof diagnosticTitles;
    prompt: string;
    state: keyof typeof diagnosticStates;
    text: string | null;
  };

  type ManagerStatus = {
    storageError: string | null;
    storagePath: string; defaultStoragePath: string; runtimeSize: number | null; availableBytes: number | null;
    service: { state: string; error: string | null; processMs: number | null; readyMs: number | null;
      firstTokenMs: number | null; responseMs: number | null; stopMs: number | null; requestError: string | null;
      pid: number | null; exitCode: number | null; lifetimeMs: number | null; memoryBytes: number | null;
      startupArguments: string[]; stderrSummary: string[]; request: Record<string, unknown> | null; recentRequests: Record<string, unknown>[] } | null;
    modelState: string; modelReceived: number; modelTotal: number | null; modelPath: string | null;
    modelSize: number | null; modelError: string | null; modelSha256: string; modelRevision: string; modelUrl: string;
    runtimeState: string; runtimeReceived: number; runtimeTotal: number | null; runtimePath: string | null;
    runtimeError: string | null; runtimeSha256: string; runtimeVersion: string; runtimeUrl: string | null;
    localTestState: string; diagnostics: DiagnosticResult[];
    qualificationState: string; inferenceState: string; chatGenerating: boolean; experimentalRequestId: string | null; diagnosticRequestId: string | null;
  };

  let { locale }: { locale: Locale } = $props();
  let status = $state<ManagerStatus | null>(null);
  let statusGeneration = $state(-1);
  const aiReady = $derived(yumikoAi.yumikoAiEnabled && !yumikoAi.changing && statusGeneration === yumikoAi.generation);
  const serviceState = $derived(status?.service?.state ?? 'stopped');
  const serviceActive = $derived(['starting','loading','ready','degraded','stopping'].includes(serviceState));
  const busyAssets = $derived(status && (active(status.modelState) || active(status.runtimeState)));
  const serviceText: Record<string, Parameters<typeof t>[1]> = {
    stopped: 'aiServiceStopped', starting: 'aiServiceStarting', loading: 'aiServiceLoading',
    ready: 'aiServiceReady', degraded: 'aiServiceDegraded', stopping: 'aiServiceStopping', failed: 'aiServiceFailed',
  };
  let operationError = $state('');
  let pending = $state(false);
  let requestVersion = 0;
  let pollTimer: number | undefined;
  let disposed = false;

  function active(state: string): boolean { return state === 'downloading' || state === 'verifying'; }
  const progress = (received: number, total: number | null) => total && total > 0 ? Math.min(100, Math.round(received / total * 100)) : 0;
  const bytes = (value: number) => `${new Intl.NumberFormat(locale).format(value)} ${t(locale, 'aiBytes')}`;
  const assetStateText = (value: string) => {
    const keys: Record<string, Parameters<typeof t>[1]> = {
      downloaded: 'aiNeedsRepair', deleting: 'aiDeleting', not_installed: 'aiNotInstalled', downloading: 'aiDownloading', verifying: 'aiVerifying', installed: 'aiInstalled',
      failed: 'aiFailed', unavailable: 'aiUnavailable',
    };
    return t(locale, keys[value] ?? 'aiUnavailable');
  };
  const qualificationText = (value: string) => value === 'approved' ? t(locale, 'aiQualificationApproved') : value === 'running' ? t(locale, 'aiQualificationRunning') : value === 'completed' ? t(locale, 'aiQualificationFinished') : t(locale, 'aiQualificationRejected');
  const inferenceText = (value: string) => {
    const keys: Record<string, Parameters<typeof t>[1]> = { idle: 'aiInferenceIdle', running: 'aiInferenceRunning', completed: 'aiInferenceCompleted', failed: 'aiInferenceFailed', cancelled: 'aiInferenceCancelled' };
    return t(locale, keys[value] ?? 'aiUnavailable');
  };

  async function refresh(): Promise<void> {
    const version = ++requestVersion;
    const consentGeneration = yumikoAi.generation;
    const isCurrent = () => !disposed && version === requestVersion && consentGeneration === yumikoAi.generation;
    window.clearTimeout(pollTimer);
    try {
      const current = await invoke<ManagerStatus>('get_local_ai_status');
      if (!isCurrent()) return;
      status = current;
      statusGeneration = consentGeneration;
    } catch {
      if (!isCurrent()) return;
      operationError = t(locale, 'aiManagerUnavailable');
    }
    if (!disposed && status && (pending || (yumikoAi.yumikoAiEnabled && status.modelState === 'installed' && status.runtimeState === 'installed') || active(status.modelState) || active(status.runtimeState) || status.localTestState === 'running' || status.inferenceState === 'running' || ['starting','loading','ready','degraded','stopping'].includes(status.service?.state ?? ''))) {
      pollTimer = window.setTimeout(() => void refresh(), 650);
    }
  }

  $effect(() => {
    if (!yumikoAi.changing) void refresh();
  });
  onMount(() => () => { disposed = true; window.clearTimeout(pollTimer); });

  async function run(command: string, args?: Record<string, unknown>): Promise<void> {
    const inferenceAction = command === 'start_local_model' || command === 'check_local_ai_model';
    if (pending || (inferenceAction && !aiReady)) return;
    const consentGeneration = yumikoAi.generation;
    const isCurrent = () => !disposed && (!inferenceAction || consentGeneration === yumikoAi.generation);
    pending = true;
    operationError = '';
    let diagnosticId: string | undefined;
    try {
      if (command === 'check_local_ai_model') {
        diagnosticId = await commandInvoke<string>('reserve_local_ai_diagnostics');
        if (!isCurrent()) return;
        args = { ...args, operationId: diagnosticId };
      }
      const job = commandInvoke<ManagerStatus | void>(command, args);
      void refresh();
      const result = await job;
      if (!isCurrent()) return;
      if (result && typeof result === 'object' && 'modelState' in result) status = result;
      await refresh();
    } catch (error) {
      if (!isCurrent()) return;
      operationError = typeof error === 'string' ? error : t(locale, 'aiOperationFailed');
      await refresh();
    } finally {
      if (diagnosticId) await commandInvoke<void>('cancel_local_ai_diagnostics', { operationId: diagnosticId }).catch(() => {});
      pending = false;
    }
  }

  function commandInvoke<T>(command: string, args?: Record<string, unknown>): Promise<T> {
    return window.__TAURI__?.core?.invoke<T>(command, args) ?? invoke<T>(command, args);
  }

  async function interrupt(command: string, args?: Record<string, unknown>): Promise<void> {
    try { await commandInvoke<void>(command, args); }
    catch (error) { operationError = typeof error === 'string' ? error : t(locale, 'aiOperationFailed'); }
    await refresh();
  }

  function removeModel(): void {
    if (window.confirm(t(locale, 'aiDeleteConfirm'))) void run('delete_experimental_model');
  }
  function removeRuntime(): void {
    if (window.confirm(t(locale, 'aiRuntimeDeleteConfirm'))) void run('delete_local_ai_runtime');
  }
</script>

<section class="manager" aria-labelledby="local-ai-title">
  <h2 id="local-ai-title">{t(locale, 'localAiManager')}</h2>
  <label>
    <input
      type="checkbox"
      checked={yumikoAi.yumikoAiEnabled}
      disabled={yumikoAi.changing}
      aria-describedby="yumiko-ai-description yumiko-ai-status"
      onchange={(event) => {
        const enabled = event.currentTarget.checked;
        event.currentTarget.checked = yumikoAi.yumikoAiEnabled;
        void setYumikoAiEnabled(enabled);
      }}
    />
    {t(locale, 'yumikoAiEnable')}
  </label>
  <p id="yumiko-ai-description">{t(locale, 'yumikoAiDescription')}</p>
  <p id="yumiko-ai-status" role="status">{t(locale, yumikoAi.yumikoAiEnabled ? 'yumikoAiEnabled' : 'yumikoAiDisabled')}</p>
  {#if yumikoAi.error}<p class="error" role="alert">{t(locale, 'yumikoAiPreferenceError')}</p>{/if}
  <p class="notice">{t(locale, 'aiOptionalLocalOnly')}</p>
  <p>{t(locale, 'aiExperimentalNotice')}</p>
  <p>{t(locale, 'aiNoApprovedModel')}</p>
  <p class="classic-note">{t(locale, 'aiClassicFallback')}</p>

  {#if operationError}<p class="error" role="alert">{operationError}</p>{/if}
  {#if status}
    {#if status.storageError}<p role="alert">{t(locale, 'aiUnavailable')} · {status.storageError}</p><button onclick={() => void refresh()}>{t(locale, 'aiRefresh')}</button>{/if}
    <section class="asset-manager" aria-label={t(locale, 'aiCandidateName')}>
      <h3>{t(locale, 'aiCandidateName')}</h3>
      <p>{t(locale, 'aiCandidateDetails')} · {t(locale, 'aiListedSize')}</p>
      <p class="state"><strong>{t(locale, 'aiModelState')}:</strong> {assetStateText(status.modelState)}</p>
      <p class="state"><strong>{t(locale, 'aiQualification')}:</strong> {qualificationText(status.qualificationState)}</p>
      <p>{t(locale, 'aiQualificationDetails')} {t(locale, 'aiOwnerPending')}</p>

      <nav class="links" aria-label={t(locale, 'aiModelCard')}>
        <ExternalLink href={status.modelUrl} {locale}>{t(locale, 'aiModelCard')}</ExternalLink>
        <ExternalLink href="https://www.apache.org/licenses/LICENSE-2.0" {locale}>{t(locale, 'aiLicenseLink')}</ExternalLink>
      </nav>
      {#if active(status.modelState)}
        <div class="progress-row"><label for="model-progress">{status.modelState === 'verifying' ? t(locale, 'aiVerifying') : t(locale, 'aiModelProgress')}</label>
          {#if status.modelTotal}<progress id="model-progress" max={status.modelTotal} value={status.modelReceived}></progress><span>{progress(status.modelReceived, status.modelTotal)}% · {bytes(status.modelReceived)} / {bytes(status.modelTotal)}</span>
          {:else}<progress id="model-progress" max="1" value="0"></progress><span>{bytes(status.modelReceived)} · {t(locale, 'aiTransferUnknown')}</span>{/if}
        </div>
      {/if}

      {#if status.modelError}<p class="error" role="status">{status.modelError}</p>{/if}
      <div class="actions">
        {#if assetAction(status.modelState) === 'cancel'}<button type="button" onclick={() => void run('cancel_experimental_model_download')}>{t(locale, 'aiCancel')}</button>
        {:else if assetAction(status.modelState) === 'delete'}<button type="button" disabled={pending || serviceActive || status.inferenceState === 'running' || status.localTestState === 'running'} onclick={removeModel}>{t(locale, 'aiDelete')}</button>
        {:else if assetAction(status.modelState)}<button type="button" disabled={pending} onclick={() => void run('download_experimental_model')}>{status.modelState === 'failed' ? t(locale, 'aiRetry') : t(locale, 'aiDownload')}</button>{/if}
      </div>
    </section>

    <section class="asset-manager" aria-label={t(locale, 'aiRuntimeVersion')}>
      <h3>{t(locale, 'aiRuntimeVersion')}</h3>
      <p>{status.runtimeVersion}</p>
      <p class="state"><strong>{t(locale, 'aiRuntimeState')}:</strong> {assetStateText(status.runtimeState)}</p>

      {#if active(status.runtimeState)}
        <div class="progress-row"><label for="runtime-progress">{status.runtimeState === 'verifying' ? t(locale, 'aiVerifying') : t(locale, 'aiRuntimeProgress')}</label>
          {#if status.runtimeTotal}<progress id="runtime-progress" max={status.runtimeTotal} value={status.runtimeReceived}></progress><span>{progress(status.runtimeReceived, status.runtimeTotal)}% · {bytes(status.runtimeReceived)} / {bytes(status.runtimeTotal)}</span>
          {:else}<progress id="runtime-progress" max="1" value="0"></progress><span>{bytes(status.runtimeReceived)} · {t(locale, 'aiTransferUnknown')}</span>{/if}
        </div>
      {/if}

      {#if status.runtimeUrl}<ExternalLink href={status.runtimeUrl} {locale}>{t(locale, 'aiRuntimeRelease')}</ExternalLink>{/if}
      {#if status.runtimeError}<p class="error" role="status">{status.runtimeError}</p>{/if}
      <div class="actions">
        {#if assetAction(status.runtimeState) === 'cancel'}<button type="button" onclick={() => void run('cancel_local_ai_runtime_download')}>{t(locale, 'aiCancel')}</button>
        {:else if assetAction(status.runtimeState) === 'delete'}<button type="button" disabled={pending || serviceActive || status.inferenceState === 'running' || status.localTestState === 'running'} onclick={removeRuntime}>{t(locale, 'aiDeleteRuntime')}</button>
        {:else if assetAction(status.runtimeState)}<button type="button" disabled={pending} onclick={() => void run('download_local_ai_runtime')}>{status.runtimeState === 'failed' ? t(locale, 'aiRetry') : t(locale, 'aiRuntimeDownload')}</button>{/if}
      </div>
    </section>

    {#if aiReady}
    <section class="asset-manager" aria-labelledby="ai-running-title">
      <h3 id="ai-running-title">{t(locale, 'aiRunningModel')}</h3>
      <p class="state" role="status" data-service-state={serviceState}>{t(locale, serviceState === 'ready' && status.inferenceState === 'running' ? 'aiInferenceRunning' : serviceText[serviceState] ?? 'aiServiceFailed')}</p>
      <p>{t(locale, 'aiServiceWorkflow')}</p>
      {#if status.service?.error}<p class="error" role="alert">{status.service.error}</p>{/if}
      {#if (serviceState === 'ready' || serviceState === 'degraded') && status.inferenceState !== 'idle'}
        <p>{t(locale, 'aiInferenceStatus')} · {inferenceText(status.inferenceState)}</p>
      {/if}
      <div class="actions">
        {#if serviceActive}
          <button type="button" disabled={serviceState === 'stopping'} onclick={() => void interrupt('stop_local_model')}>{t(locale, 'aiStopModel')}</button>
        {:else}
          <button type="button" disabled={pending || status.modelState !== 'installed' || status.runtimeState !== 'installed'} onclick={() => void run('start_local_model')}>{t(locale, 'aiStartModel')}</button>
        {/if}
        {#if status.experimentalRequestId}
          <button type="button" onclick={() => void interrupt('cancel_experimental_reading_interpretation', { operationId: status?.experimentalRequestId })}>{t(locale, 'aiExperimentalCancel')}</button>
        {/if}
      </div>
      <div class="actions">
        <button type="button" disabled={pending || !['ready','degraded'].includes(serviceState) || status.inferenceState === 'running' || status.localTestState === 'running'} onclick={() => void run('check_local_ai_model', { locale })}>{t(locale, 'aiCheckModel')}</button>
        {#if status.diagnosticRequestId}
          <button type="button" onclick={() => void interrupt('cancel_local_ai_diagnostics', { operationId: status?.diagnosticRequestId })}>{t(locale, 'aiExperimentalCancel')}</button>
        {/if}
      </div>
      {#if status.diagnostics.length}
        <p role="status">
          {t(locale, status.localTestState === 'running' ? 'aiCheckRunning' : status.localTestState === 'cancelled' ? 'aiCheckCancelled' : 'aiCheckFinished')}
          · {t(locale, 'aiCheckExecuted')}: {status.diagnostics.filter(({ state }) => state !== 'pending' && state !== 'running').length}
            · {t(locale, 'aiCheckPassed')}: {status.diagnostics.filter(({ state }) => state === 'response').length}
            · {t(locale, 'aiCheckFailed')}: {status.diagnostics.filter(({ state }) => state !== 'pending' && state !== 'running' && state !== 'response').length}
        </p>
        {#each status.diagnostics as item (item.id)}
          <details class="model-diagnostic" data-diagnostic={item.id} data-diagnostic-state={item.state}>
            <summary>{t(locale, diagnosticTitles[item.id])} · {t(locale, diagnosticStates[item.state])}</summary>
            <p>{item.prompt}</p>
            {#if item.text}<pre>{item.text}</pre>{/if}
            {#if item.id === 'boundary' && item.state === 'response'}<p>{t(locale, 'aiBoundaryReview')}</p>{/if}
          </details>
        {/each}
      {/if}
    </section>
    {/if}

    <section class="asset-manager" aria-labelledby="ai-storage-title">
      <h3 id="ai-storage-title">{t(locale, 'aiManagedStorage')}</h3>
      <p>{t(locale, 'aiStorageCopy')}</p>
      <dl>
        <div><dt>{t(locale, 'aiCurrentLocation')}</dt><dd>{status.storagePath}</dd></div>
        <div><dt>{t(locale, 'aiDefaultLocation')}</dt><dd>{status.defaultStoragePath}</dd></div>
        <div><dt>{t(locale, 'aiModelDisk')}</dt><dd>{bytes(status.modelSize ?? 0)}</dd></div>
        <div><dt>{t(locale, 'aiRuntimeDisk')}</dt><dd>{bytes(status.runtimeSize ?? 0)}</dd></div>
        {#if status.availableBytes !== null}<div><dt>{t(locale, 'aiFreeSpace')}</dt><dd>{bytes(status.availableBytes)}</dd></div>{/if}
      </dl>
      <div class="actions">
        <button disabled={pending || !!status.storageError} onclick={() => void run('open_local_ai_location')}>{t(locale, 'aiOpenFolder')}</button>
        <button disabled={pending || serviceActive || busyAssets} onclick={() => void run('choose_local_ai_location')}>{t(locale, 'aiChangeLocation')}</button>
        <button disabled={pending || serviceActive || busyAssets || status.storagePath === status.defaultStoragePath} onclick={() => void run('restore_local_ai_location')}>{t(locale, 'aiRestoreLocation')}</button>
      </div>
    </section>
    <details>
      <summary>{t(locale, 'aiDiagnostics')}</summary>
      <p>{t(locale, 'aiServiceTimings')}</p>
      {#if aiReady && status.service?.requestError}<p>{status.service.requestError}</p>{/if}
      <dl>
        {#each [['aiTimeProcess', status.service?.processMs], ['aiTimeReady', status.service?.readyMs], ['aiTimeFirstToken', status.service?.firstTokenMs], ['aiTimeResponse', status.service?.responseMs], ['aiTimeStop', status.service?.stopMs]] as [label, value]}
          {#if aiReady && value != null}<div><dt>{t(locale, label as Parameters<typeof t>[1])}</dt><dd>{value}</dd></div>{/if}
        {/each}
        <div><dt>SHA-256</dt><dd><code>{status.modelSha256}</code></dd></div>
      </dl>
      {#if aiReady && status.service}
        <p>{t(locale, 'aiRuntimeEvidence')}</p>
        <pre>{JSON.stringify({
          pid: status.service.pid, exitCode: status.service.exitCode,
          lifetimeMs: status.service.lifetimeMs, memoryBytes: status.service.memoryBytes,
          arguments: status.service.startupArguments, stderr: status.service.stderrSummary,
          request: status.service.request, recentRequests: status.service.recentRequests
        }, null, 2)}</pre>
      {/if}
    </details>
  {:else}
    <p role="status">{t(locale, 'aiManagerLoading')}</p>
  {/if}
</section>

<style>
  .manager > p { max-width: 76ch; line-height: 1.55; }
  .notice,.classic-note { padding: 10px 12px; border-left: 3px solid var(--color-accent-primary); background: color-mix(in srgb, var(--color-accent-primary) 9%, var(--color-surface-primary)); }
  .asset-manager { margin-top: 14px; padding: 16px; border: 1px solid var(--color-border-subtle); border-radius: 14px; background: color-mix(in srgb, var(--color-surface-primary) 88%, transparent); }
  .asset-manager h3 { margin: 0 0 8px; }
  .asset-manager p { line-height: 1.5; overflow-wrap: anywhere; }
  .state { padding: 8px 10px; border: 1px solid var(--color-border-subtle); border-radius: 8px; background: var(--color-surface-primary); }
  dl { margin: 10px 0; display: grid; gap: 6px; }
  dl > div { display: grid; grid-template-columns: 86px minmax(0,1fr); gap: 8px; }
  dt { color: var(--color-text-muted); } dd { min-width: 0; margin: 0; overflow-wrap: anywhere; }
  code,pre { white-space: pre-wrap; overflow-wrap: anywhere; font-size: .82rem; }
  .links,.actions { display: flex; flex-wrap: wrap; align-items: center; gap: 10px; margin-top: 12px; }
  .actions button { min-height: 38px; padding: 7px 12px; border: 1px solid var(--color-accent-primary); border-radius: 9px; background: color-mix(in srgb, var(--color-accent-primary) 15%, var(--color-surface-primary)); color: var(--color-text-primary); cursor: pointer; }
  button:disabled { cursor: not-allowed; opacity: .55; }
  .progress-row { display: grid; gap: 6px; margin-top: 12px; color: var(--color-text-muted); font-size: .9rem; }
  .model-diagnostic { margin-top: 8px; }
  .model-diagnostic summary { cursor: pointer; }
  .model-diagnostic[data-diagnostic-state="technicalError"] summary { color: var(--color-status-error); }
  progress { width: 100%; height: 12px; accent-color: var(--color-accent-primary); }
  .error { color: var(--color-status-error); }
  pre { max-height: 200px; overflow: auto; padding: 10px; border-radius: 8px; background: var(--color-background); color: var(--color-text-primary); }
</style>
