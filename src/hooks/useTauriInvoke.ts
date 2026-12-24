import type { CommandMap, CommandArgs, CommandReturn } from '../lib/commands';
import { isTauriRuntime } from '../lib/tauriRuntime';

/**
 * Type-safe wrapper around Tauri's invoke that works in both Tauri and browser environments.
 *
 * New typed API (preferred — return type inferred from command name):
 *   const tags = await tauriInvoke('get_all_tags');
 *   const detail = await tauriInvoke('get_project_detail', { id: 123 });
 *
 * Legacy API (backward compat — explicit return type):
 *   const tags = await tauriInvoke<Tag[]>('get_all_tags');
 */

// Check if we're running in Tauri environment (real or mocked).
const isTauri = isTauriRuntime();

// Lazy import real Tauri invoke (only used in actual Tauri runtime)
type InvokeFn = (cmd: string, args?: Record<string, unknown>) => Promise<unknown>;
let _tauriInvokeFn: InvokeFn | null = null;

const getRealInvoke = async (): Promise<InvokeFn | null> => {
  if (_tauriInvokeFn) return _tauriInvokeFn;
  try {
    const { invoke } = await import('@tauri-apps/api/core');
    _tauriInvokeFn = invoke as unknown as InvokeFn;
    return _tauriInvokeFn;
  } catch {
    return null;
  }
};

// Typed API: return type inferred from command name
export function tauriInvoke<T extends keyof CommandMap>(
  command: T,
  ...args: CommandArgs<T> extends Record<string, never>
    ? [args?: Record<string, never>]
    : [args: CommandArgs<T>]
): Promise<CommandReturn<T>>;

// Legacy API: explicit return type (backward compat)
export function tauriInvoke<T>(
  command: string,
  args?: Record<string, unknown>
): Promise<T>;

// Implementation
export async function tauriInvoke(
  command: string,
  args?: Record<string, unknown>,
): Promise<unknown> {
  if (!isTauri) {
    console.warn(`Tauri command '${command}' called in browser environment`);
    throw new Error(`Tauri command '${command}' not available in browser`);
  }

  // If a mock invoke is registered on window.__TAURI__ (e.g. in Playwright tests), use it
  const tauriWindow = window as Window & {
    __TAURI__?: { invoke?: unknown };
    __TAURI_INTERNALS__?: unknown;
  };
  const mockInvoke = tauriWindow.__TAURI__?.invoke;
  if (mockInvoke && typeof mockInvoke === 'function') {
    // Check if this is the real Tauri (has __TAURI_INTERNALS__) or our mock
    const isRealTauri = typeof tauriWindow.__TAURI_INTERNALS__ !== 'undefined';
    if (!isRealTauri) {
      return (mockInvoke as InvokeFn)(command, args);
    }
  }

  // Real Tauri runtime — use the official API
  const invoke = await getRealInvoke();
  if (!invoke) {
    throw new Error('Tauri invoke function not available');
  }
  return invoke(command, args);
}
