import { describe, expect, it } from 'vitest';
import { isTauriRuntime } from './tauriRuntime';

describe('isTauriRuntime', () => {
  it('returns false when no browser window is available', () => {
    expect(isTauriRuntime(undefined)).toBe(false);
  });

  it('recognizes the Tauri v2 internals global without withGlobalTauri', () => {
    expect(isTauriRuntime({ __TAURI_INTERNALS__: {} })).toBe(true);
  });

  it('recognizes the optional Tauri global used by test mocks', () => {
    expect(isTauriRuntime({ __TAURI__: {} })).toBe(true);
  });

  it('returns false in a regular browser', () => {
    expect(isTauriRuntime({})).toBe(false);
  });
});
