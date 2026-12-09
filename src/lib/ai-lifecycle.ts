export type AssetAction = 'download' | 'retry' | 'cancel' | 'delete' | null;

export function assetAction(state: string): AssetAction {
  switch (state) {
    case 'not_installed': return 'download';
    case 'failed': return 'retry';
    case 'downloading': case 'verifying': return 'cancel';
    case 'downloaded': case 'installed': return 'delete';
    default: return null;
  }
}
