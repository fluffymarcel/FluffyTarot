import { invoke } from './tauri';

const storageKey = 'fluffytarrot.yumiko-ai.v1';

export const yumikoAi = $state({
  yumikoAiEnabled: false,
  changing: false,
  error: false,
  generation: 0,
});

function savePreference(enabled: boolean): void {
  try {
    window.localStorage.setItem(storageKey, JSON.stringify({ yumikoAiEnabled: enabled }));
  } catch {
    yumikoAi.error = true;
  }
}

export function initializeYumikoAi(): void {
  try {
    const saved = JSON.parse(window.localStorage.getItem(storageKey) ?? 'null') as { yumikoAiEnabled?: unknown } | null;
    if (saved?.yumikoAiEnabled === true) void applyPreference(true, false);
  } catch { /* Missing or unreadable preferences default to disabled. */ }
}

export function setYumikoAiEnabled(enabled: boolean): Promise<void> {
  return applyPreference(enabled, true);
}

async function applyPreference(enabled: boolean, persist: boolean): Promise<void> {
  if (yumikoAi.changing) return;
  yumikoAi.changing = true;
  yumikoAi.error = false;
  yumikoAi.generation += 1;
  if (!enabled) {
    yumikoAi.yumikoAiEnabled = false;
    if (persist) savePreference(false);
  }
  try {
    await invoke<void>('set_yumiko_ai_enabled', { enabled });
    yumikoAi.yumikoAiEnabled = enabled;
    if (enabled && persist) savePreference(true);
  } catch {
    yumikoAi.error = true;
  } finally {
    yumikoAi.changing = false;
  }
}
