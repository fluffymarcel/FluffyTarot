<script lang="ts">
  import { onDestroy } from 'svelte';
  import { contextLabel, t } from '../i18n';
  import { invoke, ReadingApiError } from '../tauri';
  import type { ContextLens, Locale } from '../reading-types';
  let { locale, active, onOpen, onNewReading, compact = false, onViewAll = () => {}, onLoadStateChange }: {
    locale: Locale;
    active: boolean;
    onOpen: (readingId: string, context: { question: string; spreadName: string }) => void;
    onNewReading: () => void;
    compact?: boolean;
    onViewAll?: () => void;
    onLoadStateChange?: (loading: boolean, failedRequest?: number) => void;
  } = $props();
  type Entry = { readingId:string; requestId:string; question:string; title:string; createdAtUtcUnixMs:number; spreadId:string; spreadName:string; spreadVersion:number; cardCount:number; context:string; locale:string; status:string };
  type UnknownReservation={requestId:string;question:string;context:string;spreadName:string;createdAtUtcUnixMs:number};
  let items = $state<Entry[]>([]);
  let unknownRequests=$state<UnknownReservation[]>([]);
  let loading = $state(false);
  let failedRequest = $state<number>();
  let error = $state('');
  let loaded = $state(false);
  let loadedLocale = $state('');
  let refreshGeneration = 0;
  $effect(() => { onLoadStateChange?.(loading, failedRequest); });
  onDestroy(() => {
    refreshGeneration += 1;
    onLoadStateChange?.(false);
  });
  $effect(() => { if (active && (!loaded || loadedLocale !== locale)) void refresh(); });
  async function refresh(): Promise<void> {
    const requestedLocale=locale;
    const generation=++refreshGeneration;
    const isCurrent=()=>generation===refreshGeneration&&requestedLocale===locale;
    loading = true; error = '';
    failedRequest = undefined;
    try {
      const [response,unknown]=await Promise.all([invoke<Entry[]>('list_reading_history', { locale:requestedLocale }),invoke<UnknownReservation[]>('list_unknown_reading_reservations',{locale:requestedLocale})]);
      if(!isCurrent())return;
      items=response;unknownRequests=unknown;loaded=true; loadedLocale=requestedLocale;
    }
    catch (cause) {
      if (!isCurrent()) return;
      error = cause instanceof ReadingApiError ? cause.localized(locale) : t(locale, 'genericError');
      failedRequest = generation;
    }
    finally { if(isCurrent())loading = false; }
  }
  async function remove(entry: Entry): Promise<void> {
    if (!window.confirm(`${t(locale,'deleteConfirm')}\n\n${entry.title}`)) return;
    try { await invoke<void>('delete_reading', { readingId: entry.readingId }); await refresh(); }
    catch (cause) { error = cause instanceof ReadingApiError ? cause.localized(locale) : t(locale, 'genericError'); }
  }
  async function rename(entry:Entry):Promise<void>{
    const title=window.prompt(t(locale,'titlePrompt'),entry.title);
    if(title===null||!title.trim())return;
    try{await invoke<void>('rename_reading',{readingId:entry.readingId,title});items=items.map((item)=>item.readingId===entry.readingId?{...item,title:title.trim()}:item)}
    catch(cause){error=cause instanceof ReadingApiError?cause.localized(locale):t(locale,'genericError')}
  }
  function statusLabel(status:string):string {
    if (status === 'Complete') return t(locale,'statusComplete');
    if (status === 'Incomplete') return t(locale,'statusIncomplete');
    if (status === 'NeedsClarification') return t(locale,'statusNeedsClarification');
    if (status === 'OutsideTarot') return t(locale,'statusOutsideTarot');
    return t(locale,'statusDrawSaved');
  }
</script>

<section class="history" class:compact aria-labelledby="history-title">
  <header><div><p class="eyebrow">{t(locale,compact ? 'recentReadings' : 'journal')}</p><h1 id="history-title">{t(locale,compact ? 'recentReadings' : 'historyTitle')}</h1></div>{#if compact}<button class="quiet-button" onclick={onViewAll}>{t(locale,'viewAllHistory')}</button>{:else}<button class="quiet-button" disabled={loading} onclick={() => void refresh()}>{t(locale,'refreshHistory')}</button>{/if}</header>
  {#if loading}<p role="status">{t(locale,'historyLoading')}</p>{/if}
  {#if error}<p role="alert" class="error">{error}</p>{/if}
  {#if !loading && loaded && items.length === 0}<div class="empty"><p>{t(locale,'historyEmpty')}</p></div>{/if}
  {#each unknownRequests as pending (pending.requestId)}
    <article class="entry unknown"><div><p class="date">{t(locale,'reservationUnknownTitle')}</p><h2>{pending.question}</h2><p>{pending.spreadName} · {t(locale,'failedReadingId')}: {pending.requestId}</p><p>{t(locale,'reservationUnknownDetail')}</p></div><button class="primary-button" onclick={onNewReading}>{t(locale,'newReading')}</button></article>
  {/each}
  <div class="entries">
    {#each (compact ? items.slice(0, 4) : items) as entry (entry.readingId)}
      <article class="entry">
        <div class="entry-main"><p class="date">{new Intl.DateTimeFormat(locale,{dateStyle:'medium',timeStyle:'short'}).format(new Date(entry.createdAtUtcUnixMs))}</p><h2>{entry.title || entry.question}</h2><p>{entry.spreadName} · {entry.cardCount} {t(locale,'cards')} · {contextLabel(locale, entry.context as ContextLens)} · {t(locale,'readingStatus')}: {statusLabel(entry.status)}</p><p class="question">{entry.question}</p></div>
        <div class="entry-actions"><button class="primary-button" onclick={() => onOpen(entry.readingId,{question:entry.question,spreadName:entry.spreadName})}>{t(locale,'openReading')}</button>{#if !compact}<button class="quiet-button" onclick={() => void rename(entry)}>{t(locale,'renameReading')}</button><button class="quiet-button" onclick={() => void remove(entry)}>{t(locale,'deleteReading')}</button>{/if}</div>
      </article>
    {/each}
  </div>
</section>

<style>
  .history { width:min(100%,900px); margin:auto; padding:24px 0 60px; color:var(--color-text-primary); }
  header,.entry { display:flex; justify-content:space-between; align-items:center; gap:20px; }
  h1 { font-size:clamp(40px,5vw,62px); margin:8px 0 32px; }
  .entry { align-items:flex-start; border-top:1px solid var(--color-border-subtle); padding:22px 0; }
  h2 { font:24px Georgia,serif; margin:8px 0; }
  .entry p { color:var(--color-text-muted); font-size:13px; line-height:1.6; margin:4px 0; }
  .entry .date { color:var(--color-accent-text); font-size:11px; }
  .question { max-width:600px; }
  .entry-actions { display:flex; flex-direction:column; gap:8px; align-items:stretch; }
  .primary-button,.quiet-button { min-height:40px; padding:0 14px; cursor:pointer; }
  .primary-button { border:1px solid var(--color-accent-text); background:rgba(194,165,106,.12); color:var(--color-text-primary); }
  .quiet-button { border:0; border-bottom:1px solid var(--color-border-subtle); background:transparent; color:var(--color-text-muted); }
  .empty { border-top:1px solid var(--color-border-subtle); padding:28px 0; color:var(--color-text-muted); }
  .error { color:#e4a39a; }
  .history.compact { width:min(100%,980px); padding:20px 0 36px; }
  .history.compact h1 { margin-bottom:10px; font-size:clamp(1.4rem,2.7vw,2rem); }
  .history.compact .entry { padding:14px 0; }
  .history.compact .entry-actions { flex-direction:row; }
  @media(max-width:650px){.entry{flex-direction:column}.entry-actions{flex-direction:row}}
</style>
