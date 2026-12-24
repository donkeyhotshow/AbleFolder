/**
 * Runtime detection shared by Tauri-dependent UI and hooks.
 *
 * Tauri v2 exposes __TAURI_INTERNALS__ regardless of the optional
 * withGlobalTauri setting. __TAURI__ is also accepted for test mocks and
 * installations that explicitly enable the global API.
 */
export interface TauriRuntimeWindow {
  readonly __TAURI__?: unknown;
  readonly __TAURI_INTERNALS__?: unknown;
}

export function isTauriRuntime(
  target: TauriRuntimeWindow | null | undefined =
    typeof window === 'undefined'
      ? undefined
      : (window as Window & TauriRuntimeWindow),
): boolean {
  if (!target) return false;

  return (
    typeof target.__TAURI_INTERNALS__ !== 'undefined' ||
    typeof target.__TAURI__ !== 'undefined'
  );
}
