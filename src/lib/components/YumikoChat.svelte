<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import { t, type MessageKey } from '../i18n';
  import type { Locale } from '../reading-types';
  import { yumikoAi } from '../yumiko-ai.svelte';

  type ChatMessage = { role: 'user' | 'assistant'; text: string };
  type StoredMessage = ChatMessage & { id: string; createdAtUtcUnixMs: number; replyTo: string | null };
  type VisibleMessage = StoredMessage & { unsaved?: boolean };
  type Conversation = { revision: string; messages: StoredMessage[] };
  type ChatRequest = { id: string; phase: 'savingUser' | 'generating' | 'savingReply'; cancelled: boolean };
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
  let revision = $state<string>();
  let messages = $state<VisibleMessage[]>([]);
  let loadingHistory = $state(false);
  let clearingHistory = $state(false);
  let unsavedSubmission = $state.raw<{ id: string; text: string }>();
  let draft = $state('');
  let request = $state.raw<ChatRequest>();
  let error = $state<MessageKey>();
  const canCompose = $derived(!!revision && !loadingHistory && !clearingHistory && yumikoAi.yumikoAiEnabled && ready === true && !request);
  const canSend = $derived(open && canCompose && draft.trim().length > 0);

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
    if (!yumikoAi.yumikoAiEnabled) cancelRequest();
  });

  $effect(() => {
    if (log && (messages.length || request)) log.scrollTop = log.scrollHeight;
  });

  onDestroy(cancelRequest);

  async function openChat(): Promise<void> {
    open = true;
    if (!request && !loadingHistory && !clearingHistory) void loadConversation();
    await tick();
    if (open && dialog && !dialog.open) dialog.showModal();
  }

  function closeChat(): void {
    open = false;
    cancelRequest();
    dialog?.close();
    launcher?.focus();
  }

  async function loadConversation(): Promise<void> {
    loadingHistory = true;
    error = undefined;
    try {
      const conversation = await command<Conversation>('load_yumiko_conversation');
      if (revision !== conversation.revision) unsavedSubmission = undefined;
      revision = conversation.revision;
      messages = conversation.messages;
    } catch {
      revision = undefined;
      error = 'yumikoChatHistoryLoadError';
    } finally {
      loadingHistory = false;
    }
  }

  function showStorageError(cause: unknown, fallback: MessageKey): void {
    if (cause === 'conversationChanged') {
      revision = undefined;
      unsavedSubmission = undefined;
      error = 'yumikoChatHistoryChanged';
    } else {
      error = fallback;
    }
  }

  function cancelRequest(): void {
    if (!request || request.cancelled || request.phase === 'savingReply') return;
    const { id, phase } = request;
    request = { id, phase, cancelled: true };
    if (phase === 'generating') void command<void>('cancel_yumiko_chat', { requestId: id }).catch(() => {});
  }

  async function newChat(): Promise<void> {
    if (!revision || clearingHistory || loadingHistory) return;
    const previous = revision;
    clearingHistory = true;
    cancelRequest();
    error = undefined;
    try {
      revision = await command<string>('clear_yumiko_conversation', { revision: previous });
      messages = [];
      draft = '';
      unsavedSubmission = undefined;
      error = undefined;
    } catch (cause) {
      showStorageError(cause, 'yumikoChatHistoryClearError');
    } finally {
      clearingHistory = false;
    }
  }

  function showMessage(message: VisibleMessage): void {
    const index = messages.findIndex(({ id }) => id === message.id);
    if (index < 0) messages.push(message);
    else messages[index] = message;
  }

  function recentContext(text: string): ChatMessage[] {
    const size = (value: string) => encoder.encode(value.replaceAll('<', '\\u003c')).length;
    const context: ChatMessage[] = [{ role: 'user', text }];
    let total = size(text);
    for (let i = messages.length - 1; i > 0 && context.length < 7; i--) {
      const [user, assistant] = [messages[i - 1], messages[i]];
      if (assistant.role !== 'assistant' || assistant.unsaved || assistant.replyTo !== user.id) continue;
      total += size(user.text) + size(assistant.text);
      if (total > contextBytes) break;
      context.unshift({ role: 'user', text: user.text }, { role: 'assistant', text: assistant.text });
      i--;
    }
    return context;
  }

  async function send(): Promise<void> {
    if (!canSend || !revision) return;
    const conversation = revision;
    const text = draft.trim();
    const requestId = unsavedSubmission?.text === text ? unsavedSubmission.id : crypto.randomUUID();
    const generation = yumikoAi.generation;
    request = { id: requestId, phase: 'savingUser', cancelled: false };
    const isCurrent = () => revision === conversation && !clearingHistory && request?.id === requestId && !request.cancelled && open
      && yumikoAi.yumikoAiEnabled && generation === yumikoAi.generation;
    const alreadySaved = messages.some(({ id }) => id === requestId);
    if (!alreadySaved) showMessage({ id: requestId, role: 'user', text, createdAtUtcUnixMs: Date.now(), replyTo: null });
    draft = '';
    error = undefined;
    try {
      let user: StoredMessage;
      try {
        user = await command<StoredMessage>('save_yumiko_user_message', { revision: conversation, requestId, text });
      } catch (cause) {
        if (revision === conversation) {
          if (!alreadySaved) messages = messages.filter(({ id }) => id !== requestId);
          unsavedSubmission = { id: requestId, text };
          draft = text;
          showStorageError(cause, 'yumikoChatUserSaveError');
        }
        return;
      }
      if (revision !== conversation) return;
      showMessage(user);
      unsavedSubmission = undefined;
      if (!isCurrent()) return;

      request = { id: requestId, phase: 'generating', cancelled: false };
      let answer: string;
      try {
        answer = await command<string>('generate_yumiko_chat', { revision: conversation, requestId, messages: recentContext(user.text) });
      } catch (cause) {
        if (!isCurrent()) return;
        if (cause === 'unavailable') ready = false;
        if (cause === 'conversationChanged' || cause === 'storageUnavailable') showStorageError(cause, 'yumikoChatHistoryLoadError');
        else if (cause !== 'cancelled') error = typeof cause === 'string' ? errorLabels[cause] ?? 'yumikoChatError' : 'yumikoChatError';
        return;
      }
      if (!isCurrent()) return;

      request = { id: requestId, phase: 'savingReply', cancelled: false };
      const reply: StoredMessage = {
        id: `${requestId}:reply`, role: 'assistant', text: answer, createdAtUtcUnixMs: Date.now(), replyTo: requestId,
      };
      showMessage(reply);
      try {
        const saved = await command<StoredMessage>('save_yumiko_assistant_message', { revision: conversation, requestId });
        if (revision === conversation) showMessage(saved);
      } catch (cause) {
        if (revision === conversation) {
          showMessage({ ...reply, unsaved: true });
          showStorageError(cause, 'yumikoChatReplySaveError');
        }
      }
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
        <button type="button" class="quiet-button" disabled={!revision || loadingHistory || clearingHistory} onclick={newChat}>{t(locale, 'yumikoChatNew')}</button>
        <button type="button" class="quiet-button" onclick={closeChat}>{t(locale, 'yumikoChatClose')}</button>
      </div>
    </div>

    {#if !yumikoAi.yumikoAiEnabled}
      <p class="status" role="status">{t(locale, 'yumikoChatDisabled')}</p>
    {:else if ready !== true}
      <p class="status" role="status">{t(locale, ready === undefined ? 'yumikoChatChecking' : 'yumikoChatUnavailable')}</p>
    {/if}

    <div class="transcript" role="log" aria-label={t(locale, 'yumikoChatConversation')} bind:this={log}>
      {#if messages.length === 0 && revision && !loadingHistory}
        <p class="empty">{t(locale, 'yumikoChatEmpty')}</p>
      {/if}
      {#each messages as message (message.id)}
        <div class="message" class:user={message.role === 'user'}>
          <span>{t(locale, message.role === 'user' ? 'yumikoChatYou' : 'yumikoChatAssistant')}{#if message.unsaved} · {t(locale, 'yumikoChatNotSaved')}{/if}</span>
          <p>{message.text}</p>
        </div>
      {/each}
    </div>

    {#if loadingHistory || clearingHistory}
      <p class="status" role="status">{t(locale, clearingHistory ? 'yumikoChatHistoryClearing' : 'yumikoChatHistoryLoading')}</p>
    {:else if request}
      <p class="status" role="status">{t(locale, request.phase !== 'generating' ? 'yumikoChatSavingMessage' : request.cancelled ? 'yumikoChatStopping' : 'yumikoChatGenerating')}</p>
    {/if}
    {#if error}<p class="status" role="alert">{t(locale, error)}</p>{/if}
    <form onsubmit={(event) => { event.preventDefault(); void send(); }}>
      <label for="yumiko-chat-message">{t(locale, 'yumikoChatMessage')}</label>
      <textarea
        id="yumiko-chat-message"
        rows="3"
        maxlength={maxInput}
        disabled={!canCompose}
        bind:value={draft}
        onkeydown={handleComposerKey}
      ></textarea>
      <div class="actions">
        <button type="submit" class="primary-button" disabled={!canSend}>{t(locale, 'yumikoChatSend')}</button>
        {#if request?.phase === 'generating' && !request.cancelled}
          <button type="button" class="quiet-button" onclick={cancelRequest}>{t(locale, 'yumikoChatStop')}</button>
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
