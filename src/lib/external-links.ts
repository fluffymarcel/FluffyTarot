/** Opens only web URLs outside the app. Tauri uses the registered opener plugin. */
export async function openExternalUrl(rawUrl: string): Promise<void> {
  const url = new URL(rawUrl);
  if (!['http:', 'https:'].includes(url.protocol) || url.username || url.password) {
    throw new TypeError('Only HTTP and HTTPS links can be opened externally.');
  }

  const opener = window.__TAURI__?.opener;
  if (opener?.openUrl) {
    await opener.openUrl(url.href);
    return;
  }

  if (!window.open(url.href, '_blank', 'noopener,noreferrer')) {
    throw new Error('The external link could not be opened.');
  }
}
