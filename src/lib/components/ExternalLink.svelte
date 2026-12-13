<script lang="ts">
  import { openExternalUrl } from '../external-links';
  import { t } from '../i18n';
  import type { Locale } from '../reading-types';
  let { href, locale = 'en', children, class: className = '' }: { href: string; locale?: Locale; children: import('svelte').Snippet; class?: string } = $props();
  let failed = $state(false);

  async function activate(event: MouseEvent): Promise<void> {
    if (event.button !== 0 || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    event.preventDefault();
    failed = false;
    try { await openExternalUrl(href); }
    catch { failed = true; }
  }
</script>

<a {href} target="_blank" rel="noopener noreferrer" class={className} onclick={(event) => void activate(event)}>
  {@render children()}
</a>
{#if failed}<span role="status" class="external-error">{t(locale, 'externalLinkError')}</span>{/if}

<style>
  a { text-underline-offset: .18em; }
  a:hover { text-decoration-thickness: 2px; }
  a:focus-visible { outline: 2px solid var(--color-state-focus); outline-offset: 3px; border-radius: 2px; }
  .external-error { display: block; color: var(--color-status-error); font-size: .875rem; }
</style>
