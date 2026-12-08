import type { IpcError, Locale } from './reading-types';

declare global {
  interface Window {
    __TAURI__?: {
      core?: {
        invoke<T>(command: string, args?: Record<string, unknown>): Promise<T>;
      };
      opener?: { openUrl(url: string): Promise<void> };
    };
  }
}

export class ReadingApiError extends Error {
  readonly code: string;
  readonly messages: Record<Locale, string>;

  constructor(error: IpcError) {
    super(error.messages.en);
    this.name = 'ReadingApiError';
    this.code = error.code;
    this.messages = error.messages;
  }

  localized(locale: Locale): string { return this.messages[locale] || this.messages.en; }
}

export async function invoke<T>(command: string, args: Record<string, unknown> = {}): Promise<T> {
  const core = window.__TAURI__?.core;
  if (!core?.invoke) {
    throw new ReadingApiError({
      code: 'tauri_unavailable',
      messages: {
        en: 'Open FluffyTarrot as the desktop app to use local readings.',
        ru: 'Откройте FluffyTarrot как настольное приложение, чтобы использовать локальные расклады.',
        uk: 'Відкрийте FluffyTarrot як настільний застосунок, щоб користуватися локальними розкладами.',
      },
    });
  }
  try {
    return await core.invoke<T>(command, args);
  } catch (cause: unknown) {
    if (isIpcError(cause)) throw new ReadingApiError(cause);
    throw new ReadingApiError({
      code: 'operation_failed',
      messages: {
        en: 'The local reading service could not complete that step.',
        ru: 'Локальный сервис не смог завершить этот шаг.',
        uk: 'Локальний сервіс не зміг завершити цей крок.',
      },
    });
  }
}

function isIpcError(value: unknown): value is IpcError {
  if (!value || typeof value !== 'object') return false;
  const candidate = value as Partial<IpcError>;
  return typeof candidate.code === 'string'
    && Boolean(candidate.messages)
    && typeof candidate.messages?.en === 'string'
    && typeof candidate.messages?.ru === 'string'
    && typeof candidate.messages?.uk === 'string';
}
