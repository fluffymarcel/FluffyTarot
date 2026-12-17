<script lang="ts">
  import { onDestroy, tick } from 'svelte';
  import { t, type MessageKey } from '../i18n';
  import type { Locale } from '../reading-types';
  import YumikoSprite from './YumikoSprite.svelte';
  import type { YumikoStyle } from '../yumiko-animation';
  import { yumikoAi } from '../yumiko-ai.svelte';

  type ChatMessage = { role: 'user' | 'assistant'; text: string };
  type StoredMessage = ChatMessage & { id: string; createdAtUtcUnixMs: number; replyTo: string | null };
  type VisibleMessage = StoredMessage & { unsaved?: boolean };
  type Conversation = { id: string; messages: StoredMessage[] };
  type ConversationSummary = { id: string; title: string | null; updatedAtUtcUnixMs: number; messageCount: number };
  type ChatRequest = { id: string; conversationId: string; phase: 'savingUser' | 'generating' | 'savingReply'; cancelled: boolean; operationId?: string };
  const maxInput = 800;
  const selectionKey = 'fluffytarrot.yumiko-chat.selected.v1';
  const errorLabels: Partial<Record<string, MessageKey>> = {
    disabled: 'yumikoAiDisabled', unavailable: 'yumikoChatUnavailable',
    busy: 'yumikoChatBusy', invalidInput: 'yumikoChatInputError',
  };

  let { locale, mascotStyle }: { locale: Locale; mascotStyle?: YumikoStyle } = $props();
  let dialog = $state<HTMLDialogElement>();
  let launcher = $state<HTMLButtonElement>();
  let log = $state<HTMLDivElement>();
  let open = $state(false);
  let service = $state<{ state: string; error: string | null } | null>();
  let assetStatus = $state<{ modelState: string; runtimeState: string }>();
  let ready = $derived(['ready', 'degraded'].includes(service?.state ?? ''));
  const readinessText = $derived.by((): MessageKey => {
    if (service?.state === 'starting') return 'aiServiceStarting';
    if (service?.state === 'loading') return 'aiServiceLoading';
    if (service?.state === 'failed') return 'aiServiceFailed';
    if (assetStatus?.modelState !== undefined && assetStatus.modelState !== 'installed') return 'aiModelUnavailable';
    if (assetStatus?.runtimeState !== undefined && assetStatus.runtimeState !== 'installed') return 'aiRuntimeMissing';
    return service === undefined ? 'yumikoChatChecking' : 'yumikoChatUnavailable';
  });
  let selectedId = $state<string>();
  let conversations = $state<ConversationSummary[]>([]);
  let listVersion = 0;
  let messages = $state<VisibleMessage[]>([]);
  let historyAction = $state<MessageKey>();
  let unsavedSubmission = $state.raw<{ id: string; text: string }>();
  let draft = $state('');
  let request = $state.raw<ChatRequest>();
  let error = $state<MessageKey>();
  const currentRequest = $derived(request?.conversationId === selectedId ? request : undefined);
  const formatTime = $derived(new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' }));
  const canCompose = $derived(!!selectedId && !historyAction && yumikoAi.yumikoAiEnabled && ready === true && !request);
  const canSend = $derived(open && canCompose && draft.trim().length > 0);

  function command<T>(name: string, args?: Record<string, unknown>): Promise<T> {
    const core = window.__TAURI__?.core;
    return core ? core.invoke<T>(name, args) : Promise.reject('unavailable');
  }

  $effect(() => {
    if (!open || !yumikoAi.yumikoAiEnabled) {
      service = undefined;
      assetStatus = undefined;
      return;
    }
    const generation = yumikoAi.generation;
    let disposed = false;
    let timer: number | undefined;
    async function refresh(): Promise<void> {
      const status = await command<{
        modelState: string; runtimeState: string; service: { state: string; error: string | null } | null;
      }>('get_local_ai_status').catch(() => null);
      if (disposed || generation !== yumikoAi.generation) return;
      service = status?.service ?? null;
      assetStatus = status ?? undefined;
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
    if (!request && !historyAction) void loadHistory();
    await tick();
    if (open && dialog && !dialog.open) dialog.showModal();
  }

  function closeChat(): void {
    open = false;
    cancelRequest();
    dialog?.close();
    launcher?.focus();
  }

  async function refreshConversations(): Promise<ConversationSummary[]> {
    const version = ++listVersion;
    const entries = await command<ConversationSummary[]>('list_yumiko_conversations');
    if (version === listVersion) conversations = entries;
    return entries;
  }

  async function activateConversation(conversationId: string): Promise<void> {
    const conversation = await command<Conversation>('load_yumiko_conversation', { conversationId });
    if (selectedId !== conversation.id) {
      draft = '';
      unsavedSubmission = undefined;
    }
    selectedId = conversation.id;
    messages = conversation.messages;
    try { window.localStorage.setItem(selectionKey, conversation.id); } catch { /* Selection still works for this session. */ }
  }

  async function loadHistory(): Promise<void> {
    historyAction = 'yumikoChatHistoryLoading';
    error = undefined;
    try {
      let entries = await refreshConversations();
      let preferred = selectedId;
      try { preferred ??= window.localStorage.getItem(selectionKey) ?? undefined; } catch { /* Use the most recent conversation. */ }
      if (!entries.length) {
        preferred = await command<string>('create_yumiko_conversation');
        entries = await refreshConversations();
      }
      const id = entries.find((entry) => entry.id === preferred)?.id ?? entries[0]?.id;
      if (!id) throw new Error('Missing conversation');
      await activateConversation(id);
    } catch {
      selectedId = undefined;
      error = 'yumikoChatHistoryLoadError';
    } finally {
      historyAction = undefined;
    }
  }

  function showStorageError(cause: unknown, fallback: MessageKey): void {
    if (cause === 'conversationChanged') {
      selectedId = undefined;
      unsavedSubmission = undefined;
      error = 'yumikoChatHistoryChanged';
    } else {
      error = fallback;
    }
  }

  function cancelRequest(): void {
    if (!request || request.cancelled || request.phase === 'savingReply') return;
    const { phase } = request;
    request = { ...request, cancelled: true };
    if (phase === 'generating' && request.operationId) void command<void>('cancel_yumiko_chat', { operationId: request.operationId }).catch(() => {});
  }

  async function newChat(): Promise<void> {
    if (historyAction) return;
    historyAction = 'yumikoChatHistoryCreating';
    cancelRequest();
    error = undefined;
    let created = false;
    try {
      const id = await command<string>('create_yumiko_conversation');
      created = true;
      await activateConversation(id);
      await refreshConversations();
    } catch (cause) {
      showStorageError(cause, created ? 'yumikoChatHistoryLoadError' : 'yumikoChatHistoryCreateError');
    } finally {
      historyAction = undefined;
    }
  }

  async function selectConversation(id: string): Promise<void> {
    if (historyAction || selectedId === id) return;
    historyAction = 'yumikoChatHistoryLoading';
    cancelRequest();
    error = undefined;
    try {
      await activateConversation(id);
    } catch {
      error = 'yumikoChatHistoryLoadError';
    } finally {
      historyAction = undefined;
    }
  }

  async function deleteConversation(id: string): Promise<void> {
    if (historyAction || !window.confirm(t(locale, 'yumikoChatDeleteConfirm'))) return;
    const selected = selectedId === id;
    if (request?.conversationId === id) cancelRequest();
    historyAction = 'yumikoChatHistoryDeleting';
    error = undefined;
    let deleted = false;
    try {
      const fallback = await command<string>('delete_yumiko_conversation', { conversationId: id });
      deleted = true;
      listVersion++;
      conversations = conversations.filter((entry) => entry.id !== id);
      if (selected) {
        selectedId = undefined;
        messages = [];
        draft = '';
        unsavedSubmission = undefined;
        await activateConversation(fallback);
      }
      await refreshConversations();
    } catch {
      error = deleted ? 'yumikoChatHistoryLoadError' : 'yumikoChatDeleteError';
    } finally {
      historyAction = undefined;
    }
  }

  function showMessage(message: VisibleMessage): void {
    const index = messages.findIndex(({ id }) => id === message.id);
    if (index < 0) messages.push(message);
    else messages[index] = message;
  }

  async function send(): Promise<void> {
    if (!canSend || !selectedId) return;
    const conversationId = selectedId;
    const text = draft.trim();
    const requestId = unsavedSubmission?.text === text ? unsavedSubmission.id : crypto.randomUUID();
    const generation = yumikoAi.generation;
    request = { id: requestId, conversationId, phase: 'savingUser', cancelled: false };
    const isCurrent = () => selectedId === conversationId && request?.id === requestId && !request.cancelled && open
      && yumikoAi.yumikoAiEnabled && generation === yumikoAi.generation;
    let operationId: string | undefined;
    const alreadySaved = messages.some(({ id }) => id === requestId);
    if (!alreadySaved) showMessage({ id: requestId, role: 'user', text, createdAtUtcUnixMs: Date.now(), replyTo: null });
    draft = '';
    error = undefined;
    try {
      let user: StoredMessage;
      try {
        user = await command<StoredMessage>('save_yumiko_user_message', { conversationId, requestId, text });
        void refreshConversations().catch(() => {});
      } catch (cause) {
        if (selectedId === conversationId) {
          if (!alreadySaved) messages = messages.filter(({ id }) => id !== requestId);
          unsavedSubmission = { id: requestId, text };
          draft = text;
          showStorageError(cause, 'yumikoChatUserSaveError');
        }
        return;
      }
      if (selectedId !== conversationId) return;
      showMessage(user);
      unsavedSubmission = undefined;
      if (!isCurrent()) return;

      request = { id: requestId, conversationId, phase: 'generating', cancelled: false };
      let answer: string;
      try {
        operationId = await command<string>('reserve_yumiko_chat', { conversationId, requestId });
        if (!isCurrent()) return;
        request = { id: requestId, conversationId, phase: 'generating', cancelled: false, operationId };
        answer = await command<string>('generate_yumiko_chat', { conversationId, requestId, operationId });
      } catch (cause) {
        if (!isCurrent()) return;
        if (cause === 'unavailable') service = null;
        if (cause === 'conversationChanged' || cause === 'storageUnavailable') showStorageError(cause, 'yumikoChatHistoryLoadError');
        else if (cause !== 'cancelled') error = typeof cause === 'string' ? errorLabels[cause] ?? 'yumikoChatError' : 'yumikoChatError';
        return;
      }
      if (!isCurrent()) return;

      request = { id: requestId, conversationId, phase: 'savingReply', cancelled: false };
      const reply: StoredMessage = {
        id: `${requestId}:reply`, role: 'assistant', text: answer, createdAtUtcUnixMs: Date.now(), replyTo: requestId,
      };
      showMessage(reply);
      try {
        const saved = await command<StoredMessage>('save_yumiko_assistant_message', { conversationId, requestId });
        if (isCurrent()) showMessage(saved);
        void refreshConversations().catch(() => {});
      } catch (cause) {
        if (isCurrent()) {
          showMessage({ ...reply, unsaved: true });
          showStorageError(cause, 'yumikoChatReplySaveError');
        }
      }
    } finally {
      if (operationId) await command<void>('cancel_yumiko_chat', { operationId }).catch(() => {});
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
      <div class="chat-identity">
        {#if mascotStyle}
          <div class="chat-sprite">
            <YumikoSprite style={mascotStyle} fitted state={currentRequest?.phase === 'generating' && !currentRequest.cancelled ? 'working' : 'idle'} />
          </div>
        {/if}
        <h2 id="yumiko-chat-title">{t(locale, 'yumikoChatTitle')}</h2>
      </div>
      <div class="actions">
        <button type="button" class="quiet-button" disabled={!!historyAction} onclick={newChat}>{t(locale, 'yumikoChatNew')}</button>
        <button type="button" class="quiet-button" onclick={closeChat}>{t(locale, 'yumikoChatClose')}</button>
      </div>
    </div>

    <div class="chat-layout">
    <aside class="history" aria-labelledby="yumiko-chat-history-title">
      <h3 id="yumiko-chat-history-title">{t(locale, 'yumikoChatHistory')}</h3>
      <ul>
        {#each conversations as conversation (conversation.id)}
          {@const title = conversation.title ?? t(locale, 'yumikoChatUntitled')}
          <li class:selected={selectedId === conversation.id}>
            <button type="button" class="history-select" aria-pressed={selectedId === conversation.id}
              disabled={!!historyAction} onclick={() => void selectConversation(conversation.id)}>
              <strong>{title}</strong>
              <time datetime={new Date(conversation.updatedAtUtcUnixMs).toISOString()}>
                {formatTime.format(conversation.updatedAtUtcUnixMs)}
              </time>
              <span>{t(locale, 'yumikoChatMessageCount')} · {conversation.messageCount.toLocaleString(locale)}</span>
            </button>
            <button type="button" class="quiet-button history-delete" disabled={!!historyAction}
              aria-label={`${t(locale, 'yumikoChatDelete')} — ${title}`}
              onclick={() => void deleteConversation(conversation.id)}>{t(locale, 'yumikoChatDelete')}</button>
          </li>
        {/each}
      </ul>
    </aside>
    <div class="chat-content">
    {#if !yumikoAi.yumikoAiEnabled}
      <p class="status" role="status">{t(locale, 'yumikoChatDisabled')}</p>
    {:else if ready !== true}
      <p class="status" role="status">{t(locale, readinessText)}{#if service?.error} {service.error}{/if}</p>
    {/if}

    <div class="transcript" role="log" aria-label={t(locale, 'yumikoChatConversation')} bind:this={log}>
      {#if messages.length === 0 && selectedId && !historyAction}
        <p class="empty">{t(locale, 'yumikoChatEmpty')}</p>
      {/if}
      {#each messages as message (message.id)}
        <div class="message" class:user={message.role === 'user'}>
          <span>{t(locale, message.role === 'user' ? 'yumikoChatYou' : 'yumikoChatAssistant')}{#if message.unsaved} · {t(locale, 'yumikoChatNotSaved')}{/if}</span>
          <p>{message.text}</p>
        </div>
      {/each}
    </div>

    {#if historyAction}
      <p class="status" role="status">{t(locale, historyAction)}</p>
    {:else if request}
      <p class="status" role="status">{t(locale, request.phase !== 'generating' ? 'yumikoChatSavingMessage' : !currentRequest || request.cancelled ? 'yumikoChatStopping' : 'yumikoChatGenerating')}</p>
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
        {#if currentRequest?.phase === 'generating' && !currentRequest.cancelled}
          <button type="button" class="quiet-button" onclick={cancelRequest}>{t(locale, 'yumikoChatStop')}</button>
        {/if}
      </div>
    </form>
    </div>
    </div>
  {/if}
</dialog>
</div>

<style>
  button { white-space: normal; }
  .chat-launcher { margin-inline-end: .5rem; }
  dialog {
    box-sizing: border-box;
    width: min(56rem, calc(100vw - 1.5rem));
    max-height: calc(100vh - 1.5rem);
    max-height: calc(100dvh - 1.5rem);
    overflow: auto;
    padding: clamp(.85rem, 3vw, 1.5rem);
    border: 1px solid var(--color-border-subtle);
    border-radius: 1rem;
    background: var(--color-modal-surface);
    color: var(--color-text-primary);
  }
  dialog::backdrop { background: var(--color-modal-overlay, rgb(16 12 26 / .62)); }
  .chat-heading, .actions { display: flex; flex-wrap: wrap; align-items: center; gap: .5rem; }
  .chat-heading { justify-content: space-between; }
  .chat-identity { display: flex; align-items: center; min-width: 0; gap: .65rem; }
  .chat-sprite { width: 2.65rem; flex: 0 0 2.65rem; }
  .chat-content, form { min-width: 0; }
  .chat-heading h2, .status { overflow-wrap: anywhere; }
  .chat-layout { display: grid; grid-template-columns: minmax(11rem, 1fr) minmax(0, 2.3fr); gap: 1rem; margin-top: .65rem; }
  .history { min-width: 0; }
  .history h3 { margin: .25rem 0; font-size: .95rem; }
  .history ul { display: grid; gap: .4rem; list-style: none; padding: 0; margin: 0; max-height: min(52dvh, 26rem); overflow-y: auto; }
  .history li { display: flex; align-items: center; min-width: 0; border: 1px solid var(--color-border-subtle); border-radius: .65rem; }
  .history li.selected { border-color: var(--color-accent-primary); background: var(--color-state-active); }
  .history-select { flex: 1; display: grid; gap: .15rem; min-width: 0; border: 0; padding: .5rem; background: transparent; color: var(--color-control-text); text-align: start; overflow-wrap: anywhere; cursor: pointer; }
  .history-select time, .history-select span { color: var(--color-text-muted); font-size: .8rem; }
  .history-delete { margin-inline-end: .3rem; }
  @media (max-width: 42rem) {
    .chat-layout { grid-template-columns: 1fr; gap: .5rem; }
    .history ul { max-height: 24dvh; }
  }
  h2, .status { margin: .25rem 0; }
  .status, .empty, .message span { color: var(--color-text-muted); }
  .transcript {
    display: flex;
    flex-direction: column;
    gap: .65rem;
    min-height: 6rem;
    max-height: min(42vh, 24rem);
    overflow-y: auto;
    margin: .75rem 0;
    padding: .65rem;
    border: 1px solid var(--color-border-subtle);
    border-radius: .75rem;
  }
  .message {
    align-self: flex-start;
    max-width: 90%;
    padding: .55rem .75rem;
    border: 1px solid var(--color-border-subtle);
    border-radius: .75rem;
    overflow-wrap: anywhere;
  }
  .message.user { align-self: flex-end; background: color-mix(in srgb, var(--color-accent-primary) 12%, var(--color-surface-primary)); }
  .message span { font-size: .85rem; }
  .message p { margin: .25rem 0 0; white-space: pre-wrap; }
  form { display: grid; gap: .45rem; margin-top: .65rem; }
  textarea {
    box-sizing: border-box;
    width: 100%;
    resize: vertical;
    font: inherit;
    color: var(--color-input-text);
    background: var(--color-input-background);
    border: 1px solid var(--color-input-border);
    border-radius: .45rem;
    padding: .55rem;
  }
</style>
