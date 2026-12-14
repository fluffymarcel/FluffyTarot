import { invoke } from './tauri';

const STORAGE_KEY = 'fluffytarrot.updates.v1';
const DAY_MS = 24 * 60 * 60 * 1000;
const RELEASE_URL = /^https:\/\/github\.com\/fluffymarcel\/FluffyTarot\/releases\/tag\/[vV]?[0-9][0-9A-Za-z.+-]*$/;

type BuildIdentity = { sourceCommit: string; buildId: string; builtAt: string };
type ApplicationBuild = { version: string; identity: BuildIdentity | null };
type Release = { versionLabel: string; publishedAt: number | null; notes: string; url: string; build: BuildIdentity | null };
type Result = { status: 'current' | 'noReleases' | 'unverifiedBuild' } | { status: 'available'; release: Release };
type Check = { current: ApplicationBuild; result: Result };
type SavedCheck = { checkedAt: number; check: Check };
const errorKinds = ['offline', 'timeout', 'rateLimited', 'http', 'manifestMissing', 'invalidMetadata', 'unsafeRedirect'] as const;
type UpdateError = typeof errorKinds[number];
type Retry = { until: number; kind: UpdateError };
type Preferences = { automatic: boolean; lastAttempt: number | null; lastSuccess: SavedCheck | null; retry: Retry | null };

function time(value: unknown): value is number {
  return typeof value === 'number' && Number.isFinite(value) && value >= 0 && value <= 8.64e15;
}

function identity(value: unknown): value is BuildIdentity | null {
  if (value === null) return true;
  if (!value || typeof value !== 'object') return false;
  const build = value as Partial<BuildIdentity>;
  return typeof build.sourceCommit === 'string' && /^[0-9a-f]{40}$/i.test(build.sourceCommit)
    && typeof build.buildId === 'string' && /^[0-9A-Za-z][0-9A-Za-z._-]{0,79}$/.test(build.buildId)
    && typeof build.builtAt === 'string' && time(Date.parse(build.builtAt));
}

export function sameApplicationBuild(a: ApplicationBuild, b: ApplicationBuild | null): boolean {
  return !!b && a.version === b.version && a.identity?.buildId === b.identity?.buildId
    && a.identity?.sourceCommit === b.identity?.sourceCommit && a.identity?.builtAt === b.identity?.builtAt;
}

function savedCheck(value: unknown): value is SavedCheck {
  if (!value || typeof value !== 'object') return false;
  const saved = value as Partial<SavedCheck>;
  if (!time(saved.checkedAt) || typeof saved.check?.current?.version !== 'string' || !identity(saved.check.current.identity)) return false;
  const result = saved.check.result;
  if (result?.status === 'current' || result?.status === 'noReleases' || result?.status === 'unverifiedBuild') return true;
  const release = result?.status === 'available' ? result.release : null;
  return !!release && typeof release.versionLabel === 'string' && (release.publishedAt === null || time(release.publishedAt))
    && typeof release.notes === 'string' && release.notes.length <= 64_001
    && typeof release.url === 'string' && RELEASE_URL.test(release.url) && identity(release.build);
}

function loadPreferences(): Preferences {
  try {
    const saved = JSON.parse(window.localStorage.getItem(STORAGE_KEY) ?? 'null') as Partial<Preferences> | null;
    if (saved && typeof saved === 'object') {
      return {
        automatic: saved.automatic !== false,
        lastAttempt: time(saved.lastAttempt) ? saved.lastAttempt : null,
        lastSuccess: savedCheck(saved.lastSuccess) ? saved.lastSuccess : null,
        retry: saved.retry && time(saved.retry.until) && errorKinds.includes(saved.retry.kind) ? saved.retry : null,
      };
    }
  } catch { /* Settings remain usable when storage is unavailable. */ }
  return { automatic: true, lastAttempt: null, lastSuccess: null, retry: null };
}

export const updates = $state({
  preferences: { automatic: true, lastAttempt: null, lastSuccess: null, retry: null } as Preferences,
  current: null as ApplicationBuild | null,
  checking: false,
  error: null as UpdateError | null,
});

let initialized = false;

export function initializeUpdates(): void {
  if (initialized) return;
  initialized = true;
  updates.preferences = loadPreferences();
  const retry = updates.preferences.retry;
  if (retry && retry.until > Date.now()) updates.error = retry.kind;
  void invoke<ApplicationBuild>('get_application_build').then(build => {
    updates.current = build;
  }).catch(() => { /* A successful check can also supply the version. */ });
}

function savePreferences(changes: Partial<Preferences>): boolean {
  const next = { ...loadPreferences(), ...changes };
  updates.preferences = next;
  try {
    window.localStorage.setItem(STORAGE_KEY, JSON.stringify(next));
    return true;
  } catch { return false; }
}

export function setAutomaticChecks(enabled: boolean): void {
  initializeUpdates();
  savePreferences({ automatic: enabled });
}

export async function checkForUpdates(automatic = false): Promise<void> {
  initializeUpdates();
  if (updates.checking) return;
  const core = window.__TAURI__?.core;
  if (!core) {
    if (!automatic) updates.error = 'http';
    return;
  }
  const previous = loadPreferences();
  const now = Date.now();
  const retry = previous.retry ?? updates.preferences.retry;
  if (retry && retry.until > now && (automatic || retry.kind === 'rateLimited')) {
    if (!automatic) updates.error = retry.kind;
    return;
  }
  if (automatic) {
    // Re-read the attempt so a freshly opened window honors the persisted interval.
    const lastAttempt = Math.max(previous.lastAttempt ?? -Infinity, updates.preferences.lastAttempt ?? -Infinity);
    if (!updates.preferences.automatic || !previous.automatic || now - lastAttempt < DAY_MS) return;
    // With no persistent record, a future launch could retry before the interval expires.
    if (!savePreferences({ lastAttempt: now })) return;
  }

  updates.checking = true;
  updates.error = null;
  try {
    const check = await core.invoke<Check>('check_for_updates');
    updates.current = check.current;
    savePreferences({ lastSuccess: { checkedAt: Date.now(), check }, retry: null });
  } catch (error) {
    const failure = error && typeof error === 'object' ? error as { kind?: UpdateError; retryAt?: unknown } : null;
    const kind = failure?.kind && errorKinds.includes(failure.kind) ? failure.kind : 'http';
    updates.error = kind;
    savePreferences({ retry: time(failure?.retryAt) && failure.retryAt > Date.now() ? { until: failure.retryAt, kind } : null });
  } finally {
    updates.checking = false;
  }
}
