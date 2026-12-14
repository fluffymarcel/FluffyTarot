<script lang="ts">
  import { onMount } from 'svelte';
  import { t, type MessageKey } from '../i18n';
  import type { Locale } from '../reading-types';
  import { checkForUpdates, initializeUpdates, sameApplicationBuild, setAutomaticChecks, updates } from '../updates.svelte';
  import ExternalLink from './ExternalLink.svelte';

  let { locale }: { locale: Locale } = $props();
  onMount(initializeUpdates);
  const successful = $derived(updates.preferences.lastSuccess);
  const result = $derived(successful && sameApplicationBuild(successful.check.current, updates.current) ? successful.check.result : null);
  const errors = {
    offline: 'updateOffline', timeout: 'updateTimeout', rateLimited: 'updateRateLimited',
    http: 'updateServiceError', manifestMissing: 'updateManifestMissing', invalidMetadata: 'updateInvalidMetadata', unsafeRedirect: 'updateUnsafeRedirect',
  } satisfies Record<string, MessageKey>;
  const status = $derived(
    updates.checking ? 'updateChecking'
      : updates.error ? errors[updates.error]
        : result?.status === 'available'
          ? (result.release.versionLabel === updates.current?.version ? 'updateBuildAvailable' : 'updateAvailable')
          : result?.status === 'unverifiedBuild' ? 'updateUnverifiedBuild'
          : result?.status === 'current' ? 'updateCurrent'
            : result?.status === 'noReleases' ? 'updateNoReleases' : 'updateNotChecked',
  );
  const formatter = $derived(new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }));
</script>

<h2 id="updates-title">{t(locale, 'updatesTitle')}</h2>
<label>
  <input type="checkbox" checked={updates.preferences.automatic}
    onchange={(event) => setAutomaticChecks(event.currentTarget.checked)} />
  {t(locale, 'updateAutomatic')}
</label>
<dl>
  <div><dt>{t(locale, 'updateCurrentVersion')}</dt><dd>{updates.current?.version ?? '—'}</dd></div>
  {#if updates.current?.identity}
    <div><dt>{t(locale, 'updateBuildId')}</dt><dd>{updates.current.identity.buildId}</dd></div>
  {/if}
  <div><dt>{t(locale, 'updateLastCheck')}</dt><dd>{successful ? formatter.format(successful.checkedAt) : '—'}</dd></div>
</dl>
<button type="button" disabled={updates.checking} onclick={() => void checkForUpdates()}>
  {t(locale, 'updateCheckButton')}
</button>
<p role="status" data-update-status={status}>{t(locale, status)}</p>
{#if updates.error && updates.preferences.retry && updates.preferences.retry.until > Date.now()}
  <p>{t(locale, 'updateRetryAfter')} {formatter.format(updates.preferences.retry.until)}</p>
{/if}
{#if result?.status === 'available'}
  <dl>
    <div><dt>{t(locale, 'updateAvailableVersion')}</dt><dd>{result.release.versionLabel}</dd></div>
    {#if result.release.build}
      <div><dt>{t(locale, 'updateBuildId')}</dt><dd>{result.release.build.buildId}</dd></div>
    {/if}
    {#if result.release.publishedAt !== null}
      <div><dt>{t(locale, 'updatePublished')}</dt><dd>{formatter.format(result.release.publishedAt)}</dd></div>
    {/if}
  </dl>
  <details>
    <summary>{t(locale, 'updateNotes')}</summary>
    <p class="notes">{result.release.notes || t(locale, 'updateNoNotes')}</p>
  </details>
  <p><ExternalLink href={result.release.url} {locale}>{t(locale, 'updateReleaseLink')}</ExternalLink></p>
{/if}

<style>
  label { display: flex; gap: .5rem; align-items: baseline; }
  dl { display: grid; gap: .35rem; }
  dl div { display: flex; flex-wrap: wrap; gap: .4rem 1rem; }
  dt { font-weight: 600; }
  dd { margin: 0; }
  button { padding: .45rem .7rem; border: 1px solid var(--color-control-border); border-radius: .45rem; color: var(--color-control-text); background: var(--color-control-background); }
  button:focus-visible { outline: 2px solid var(--color-state-focus); outline-offset: 2px; }
  .notes { white-space: pre-wrap; overflow-wrap: anywhere; }
</style>
