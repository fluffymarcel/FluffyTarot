<script lang="ts">
  import { onMount } from 'svelte';
  import type { Locale } from '../reading-types';
  import { invoke } from '../tauri';

  let { locale, settings }: { locale: Locale; settings: boolean } = $props();
  type Candidate = {
    id: string;
    path: string;
    counts: { readings: number; conversations: number; messages: number };
    preferences: boolean;
    status: 'available' | 'recovered' | 'newerSchema' | 'busy' | 'unavailable';
    active: boolean;
  };
  const labels = {
    en: {
      title: 'Recover an older profile',
      found: 'Older FluffyTarrot data is available. Choose one profile to open as a separate copy. Existing readings and chats will stay in their original profiles.',
      browse: 'Find a profile folder', use: 'Use this profile', active: 'In use', saved: 'Already copied',
      readings: 'Readings', chats: 'Chats', messages: 'Messages', preferences: 'Appearance and browser data found',
      confirm: 'Back up this profile and activate a separate copy after restarting?',
      newerSchema: 'This database needs a newer app version. The original was left intact.',
      busy: 'The profile changed or is in use. Close the other application and try again.',
      unavailable: 'The profile could not be read or verified. Check the folder and try again.',
      queued: 'Profile selected. Restart to open it.', restart: 'Restart FluffyTarrot',
    },
    ru: {
      title: 'Восстановление старого профиля',
      found: 'Найдены старые данные FluffyTarrot. Выберите профиль для открытия отдельной копии. Исходные расклады и чаты останутся в своих профилях.',
      browse: 'Найти папку профиля', use: 'Использовать этот профиль', active: 'Используется', saved: 'Уже скопирован',
      readings: 'Расклады', chats: 'Чаты', messages: 'Сообщения', preferences: 'Найдены настройки оформления и данные браузера',
      confirm: 'Создать резервную копию профиля и открыть отдельную копию после перезапуска?',
      newerSchema: 'Базу создала более новая версия приложения. Исходные данные сохранены.',
      busy: 'Профиль изменился или используется. Закройте другое приложение и попробуйте ещё раз.',
      unavailable: 'Не удалось прочитать или проверить профиль. Проверьте папку и попробуйте ещё раз.',
      queued: 'Профиль выбран. Перезапустите приложение, чтобы его открыть.', restart: 'Перезапустить FluffyTarrot',
    },
    uk: {
      title: 'Відновлення старого профілю',
      found: 'Знайдено старі дані FluffyTarrot. Виберіть профіль, щоб відкрити окрему копію. Початкові розклади й чати залишаться у своїх профілях.',
      browse: 'Знайти папку профілю', use: 'Використати цей профіль', active: 'Використовується', saved: 'Уже скопійовано',
      readings: 'Розклади', chats: 'Чати', messages: 'Повідомлення', preferences: 'Знайдено налаштування оформлення й дані браузера',
      confirm: 'Створити резервну копію профілю й відкрити окрему копію після перезапуску?',
      newerSchema: 'Базу створено новішою версією застосунку. Початкові дані збережено.',
      busy: 'Профіль змінився або використовується. Закрийте інший застосунок і спробуйте ще раз.',
      unavailable: 'Не вдалося прочитати або перевірити профіль. Перевірте папку й спробуйте ще раз.',
      queued: 'Профіль вибрано. Перезапустіть застосунок, щоб відкрити його.', restart: 'Перезапустити FluffyTarrot',
    },
  } as const;
  const copy = $derived(labels[locale]);
  let candidates = $state<Candidate[]>([]);
  let pending = $state(false);
  let selected = $state(false);
  let error = $state<'newerSchema' | 'busy' | 'unavailable'>();
  const visible = $derived(settings ? candidates : candidates.some(candidate => candidate.active) ? [] : candidates.filter(candidate => candidate.status !== 'recovered'));
  function showError(cause: unknown) {
    error = cause === 'newerSchema' || cause === 'busy' ? cause : 'unavailable';
  }
  onMount(() => {
    if (!window.__TAURI__?.core) return;
    let mounted = true;
    void invoke<Candidate[]>('list_profile_recovery').then(result => { if (mounted) candidates = result; })
      .catch(cause => { if (mounted) showError(cause); });
    return () => { mounted = false; };
  });
  async function browse() {
    pending = true;
    error = undefined;
    try {
      const candidate = await invoke<Candidate | null>('choose_profile_recovery');
      if (candidate && !candidates.some(existing => existing.id === candidate.id)) candidates.push(candidate);
    } catch (cause) { showError(cause); }
    finally { pending = false; }
  }
  async function recover(candidate: Candidate) {
    if (!window.confirm(copy.confirm)) return;
    pending = true;
    error = undefined;
    try {
      await invoke('restore_profile_copy', { id: candidate.id });
      selected = true;
    } catch (cause) { showError(cause); }
    finally { pending = false; }
  }
</script>

{#if settings || visible.length || selected || error}
  <section class="recovery" aria-label={copy.title}>
    <h2>{copy.title}</h2>
    {#if visible.length}<p>{copy.found}</p>{/if}
    {#each visible as candidate (candidate.id)}
      <article>
        <strong>{candidate.path}</strong>
        {#if candidate.status === 'available' || candidate.status === 'recovered'}
          <p>{copy.readings} {candidate.counts.readings} · {copy.chats} {candidate.counts.conversations} · {copy.messages} {candidate.counts.messages}
            {#if candidate.preferences} · {copy.preferences}{/if}
          </p>
          {#if candidate.active}<p>{copy.active}</p>
          {:else}<button type="button" disabled={pending || selected} onclick={() => void recover(candidate)}>{copy.use}{#if candidate.status === 'recovered'} · {copy.saved}{/if}</button>{/if}
        {:else}<p role="status">{copy[candidate.status]}</p>{/if}
      </article>
    {/each}
    {#if !selected}<button type="button" disabled={pending} onclick={() => void browse()}>{copy.browse}</button>{/if}
    {#if selected}
      <p role="status">{copy.queued}</p>
      <button type="button" onclick={() => void invoke('restart_after_recovery').catch(showError)}>{copy.restart}</button>
    {/if}
    {#if error}<p role="alert">{copy[error]}</p>{/if}
  </section>
{/if}

<style>
  .recovery { margin-block: 1rem; padding: 1rem; border: 1px solid var(--color-border-subtle); background: var(--color-surface-primary); overflow-wrap: anywhere; }
  article { margin-block: .75rem; }
  h2, p { margin-block: .35rem; }
  button { padding: .35rem .65rem; border: 1px solid var(--color-control-border); background: var(--color-control-background); color: var(--color-control-text); }
</style>
