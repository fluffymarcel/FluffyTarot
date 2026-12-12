<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import { t, type MessageKey } from '../i18n';
  import type { Locale } from '../reading-types';
  import { yumikoAi } from '../yumiko-ai.svelte';

  type ChatMessage = { role: 'user' | 'assistant'; text: string };
  type ChatRequest = { id: string; text: string; cancelled: boolean };
  const maxInput = 800;
  const contextBytes = 5_000;
  const encoder = new TextEncoder();
  const errorLabels: Partial<Record<string, MessageKey>> = {
    disabled: 'yumikoAiDisabled', unavailable: 'yumikoChatUnavailable',
    busy: 'yumikoChatBusy', invalidInput: 'yumikoChatInputError',
  };

  let { locale }: { locale: Locale } = $props();
  let dialog = $state<HTMLDialogElement>();
  let launcher = $state<HTMLButtonElement>();
  let log = $state<HTMLDivElement>();
  let open = $state(false);
  let ready = $state<boolean | undefined>();
  let messages = $state<ChatMessage[]>([]);
  let draft = $state('');
  let request = $state.raw<ChatRequest>();
  let error = $state<MessageKey>();
  const canSend = $derived(open && yumikoAi.yumikoAiEnabled && ready === true && !request && draft.trim().length > 0);

  function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
    const core = window.__TAURI__?.core;
    return core ? core.invoke<T>(name, args) : Promise.reject('unavailable');
  }

  $effect(() => {
    if (!open || !yumikoAi.yumikoAiEnabled) {
      ready = undefined;
      return;
    }
    const generation = yumikoAi.generation;
    let disposed = false;
    let timer: number | undefined;
    async function refresh(): Promise<void> {
      const available = await command<void>('get_yumiko_chat_readiness').then(() => true, () => false);
      if (disposed || generation !== yumikoAi.generation) return;
      ready = available;
      timer = window.setTimeout(refresh, 1_000);
    }
    void refresh();
    return () => { disposed = true; window.clearTimeout(timer); };
  });

  $effect(() => {
    if (!yumikoAi.yumikoAiEnabled) cancelRequest(true);
  });

  $effect(() => {
    if (log && (messages.length || request)) log.scrollTop = log.scrollHeight;
  });

  onDestroy(() => cancelRequest(false));

  async function openChat(): Promise<void> {
    open = true;
    await tick();
    if (open && dialog && !dialog.open) dialog.showModal();
  }

  function closeChat(): void {
    open = false;
    cancelRequest(true);
    dialog?.close();
    launcher?.focus();
  }

  function cancelRequest(restoreDraft: boolean): void {
    if (!request || request.cancelled) return;
    const { id, text } = request;
    request = { id, text, cancelled: true };
    if (restoreDraft && !draft) draft = text;
    void command<void>('cancel_yumiko_chat', { requestId: id }).catch(() => {});
  }

  function newChat(): void {
    cancelRequest(false);
    messages = [];
    draft = '';
    error = undefined;
  }

  function recentContext(text: string): ChatMessage[] {
    const size = (value: string) => encoder.encode(value.replaceAll('<', '\\u003c')).length;
    const context: ChatMessage[] = [{ role: 'user', text }];
    let total = size(text);
    for (let i = messages.length - 2; i >= 0 && context.length < 7; i -= 2) {
      const [user, assistant] = [messages[i], messages[i + 1]];
      total += size(user.text) + size(assistant.text);
      if (total > contextBytes) break;
      context.unshift(user, assistant);
    }
    return context;
  }

  async function send(): Promise<void> {
    if (!canSend) return;
    const text = draft.trim();
    const requestId = crypto.randomUUID();
    const generation = yumikoAi.generation;
    request = { id: requestId, text, cancelled: false };
    const isCurrent = () => request?.id === requestId && !request.cancelled && open
      && yumikoAi.yumikoAiEnabled && generation === yumikoAi.generation;
    draft = '';
    error = undefined;
    try {
      const answer = await command<string>('generate_yumiko_chat', { requestId, messages: recentContext(text) });
      if (isCurrent()) messages.push({ role: 'user', text }, { role: 'assistant', text: answer });
    } catch (cause) {
      if (!isCurrent()) return;
      draft = text;
      if (cause === 'unavailable') ready = false;
      if (cause !== 'cancelled') error = typeof cause === 'string' ? errorLabels[cause] ?? 'yumikoChatError' : 'yumikoChatError';
    } finally {
      if (request?.id === requestId) request = undefined;
    }
  }

  function handleComposerKey(event: KeyboardEvent): void {
    if (event.key !== 'Enter' || event.shiftKey || event.isComposing || event.keyCode === 229) return;
    event.preventDefault();
    void send();
  }
</script>

<div class="chat-launcher">
  <button type="button" class="quiet-button" aria-haspopup="dialog" bind:this={launcher} onclick={openChat}>
    {t(locale, 'yumikoChatTitle')}
  </button>
<dialog bind:this={dialog} aria-labelledby="yumiko-chat-title" oncancel={(event) => { event.preventDefault(); closeChat(); }}>
  {#if open}
    <div class="chat-heading">
      <h2 id="yumiko-chat-title">{t(locale, 'yumikoChatTitle')}</h2>
      <div class="actions">
        <button type="button" class="quiet-button" onclick={newChat}>{t(locale, 'yumikoChatNew')}</button>
        <button type="button" class="quiet-button" onclick={closeChat}>{t(locale, 'yumikoChatClose')}</button>
      </div>
    </div>

    {#if !yumikoAi.yumikoAiEnabled}
      <p class="status" role="status">{t(locale, 'yumikoChatDisabled')}</p>
    {:else if ready !== true}
      <p class="status" role="status">{t(locale, ready === undefined ? 'yumikoChatChecking' : 'yumikoChatUnavailable')}</p>
    {/if}

    <div class="transcript" role="log" aria-label={t(locale, 'yumikoChatConversation')} bind:this={log}>
      {#if messages.length === 0 && (!request || request.cancelled)}
        <p class="empty">{t(locale, 'yumikoChatEmpty')}</p>
      {/if}
      {#each messages as message}
        <div class="message" class:user={message.role === 'user'}>
          <span>{t(locale, message.role === 'user' ? 'yumikoChatYou' : 'yumikoChatAssistant')}</span>
          <p>{message.text}</p>
        </div>
      {/each}
      {#if request && !request.cancelled}
        <div class="message user">
          <span>{t(locale, 'yumikoChatYou')}</span>
          <p>{request.text}</p>
        </div>
      {/if}
    </div>

    {#if request}
      <p class="status" role="status">{t(locale, request.cancelled ? 'yumikoChatStopping' : 'yumikoChatGenerating')}</p>
    {/if}
    {#if error}<p class="status" role="alert">{t(locale, error)}</p>{/if}
    <form onsubmit={(event) => { event.preventDefault(); void send(); }}>
      <label for="yumiko-chat-message">{t(locale, 'yumikoChatMessage')}</label>
      <textarea
        id="yumiko-chat-message"
        rows="3"
        maxlength={maxInput}
        disabled={!yumikoAi.yumikoAiEnabled || ready !== true || !!request}
        bind:value={draft}
        onkeydown={handleComposerKey}
      ></textarea>
      <div class="actions">
        <button type="submit" class="primary-button" disabled={!canSend}>{t(locale, 'yumikoChatSend')}</button>
        {#if request && !request.cancelled}
          <button type="button" class="quiet-button" onclick={() => cancelRequest(true)}>{t(locale, 'yumikoChatStop')}</button>
        {/if}
      </div>
    </form>
  {/if}
</dialog>
</div>

<style>
  button { white-space: normal; }
  .chat-launcher { margin-inline-end: .5rem; }
  dialog {
    box-sizing: border-box;
    width: min(42rem, calc(100vw - 1.5rem));
    max-height: calc(100dvh - 1.5rem);
    padding: clamp(.85rem, 3vw, 1.5rem);
    border: 1px solid var(--line);
    border-radius: 1rem;
    background: var(--surface);
    color: var(--ink);
  }
  dialog::backdrop { background: rgb(16 12 26 / .62); }
  .chat-heading, .actions { display: flex; flex-wrap: wrap; align-items: center; gap: .5rem; }
  .chat-heading { justify-content: space-between; }
  h2, .status { margin: .25rem 0; }
  .status, .empty, .message span { color: var(--muted); }
  .transcript {
    display: flex;
    flex-direction: column;
    gap: .65rem;
    min-height: 6rem;
    max-height: min(42vh, 24rem);
    overflow-y: auto;
    margin: .75rem 0;
    padding: .65rem;
    border: 1px solid var(--line);
    border-radius: .75rem;
  }
  .message {
    align-self: flex-start;
    max-width: 90%;
    padding: .55rem .75rem;
    border: 1px solid var(--line);
    border-radius: .75rem;
    overflow-wrap: anywhere;
  }
  .message.user { align-self: flex-end; background: color-mix(in srgb, var(--accent) 12%, var(--surface)); }
  .message span { font-size: .85rem; }
  .message p { margin: .25rem 0 0; white-space: pre-wrap; }
  form { display: grid; gap: .45rem; margin-top: .65rem; }
  textarea {
    box-sizing: border-box;
    width: 100%;
    resize: vertical;
    font: inherit;
    color: var(--ink);
    background: var(--surface);
    border: 1px solid var(--line);
    border-radius: .45rem;
    padding: .55rem;
  }
</style>
