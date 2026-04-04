import { Outlet, NavLink, useNavigate } from 'react-router-dom';
import { AudioPlayer } from '../components/audio/AudioPlayer';
import { useAudioStore } from '../stores/audioStore';
import { useEffect, useCallback } from 'react';
import { useLibraryStore } from '../stores/libraryStore';
import { useSpotifyAuthStatus } from '../hooks/useSpotify';
import { useSpotifyPlayer } from '../hooks/useSpotifyPlayer';
import { useSpotifyPlayerStore } from '../stores/spotifyPlayerStore';
import { SyncIndicator } from '../components/ui/SyncIndicator';

import { useRestoreSession } from '../hooks/useAuth';
import { isModKey } from '../lib/platform';
import { logger } from '../lib/logger';
import { useTranslation } from '../lib/i18n';
import { LanguageSwitcher } from '../components/ui/LanguageSwitcher';

export function AppLayout() {
  const { t } = useTranslation();
  const currentBounce = useAudioStore((s) => s.currentBounce);
  const navigate = useNavigate();
  const setSearchQuery = useLibraryStore((s) => s.setSearchQuery);

  // Restore Supabase session on mount
  const restoreSession = useRestoreSession();
  useEffect(() => {
    restoreSession.mutate();
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  // Spotify auth status + SDK init
  const { data: authStatus } = useSpotifyAuthStatus();
  const setAuthStatus = useSpotifyPlayerStore((s) => s.setAuthStatus);
  useEffect(() => {
    if (authStatus) setAuthStatus(authStatus);
  }, [authStatus, setAuthStatus]);
  useSpotifyPlayer(authStatus?.logged_in ?? false, authStatus?.is_premium ?? false);

  const handleKeyDown = useCallback((e: KeyboardEvent) => {
    const target = e.target as HTMLElement;
    const isInput = target.tagName === 'INPUT' || target.tagName === 'TEXTAREA' || target.tagName === 'SELECT';

    if ((isModKey(e) && e.key === 'f') || (e.key === '/' && !isInput)) {
      e.preventDefault();
      const searchInput = document.getElementById('search-input');
      searchInput?.focus();
    }

    if (e.key === ' ' && !isInput) {
      e.preventDefault();
      const audio = useAudioStore.getState().audioElement;
      if (audio.src) {
        if (audio.paused) audio.play();
        else audio.pause();
      }
    }

    if (e.key === 'Escape') {
      if (isInput) {
        (target as HTMLInputElement).blur();
        if (target.id === 'search-input') {
          setSearchQuery('');
        }
      } else {
        navigate('/');
      }
    }

    if (isModKey(e) && e.shiftKey && e.key === 'R') {
      e.preventDefault();
      window.dispatchEvent(new CustomEvent('random-project'));
      return;
    }

    if (isModKey(e) && e.key === 'r') {
      e.preventDefault();
      // Trigger refresh via custom event
      window.dispatchEvent(new CustomEvent('refresh-library'));
    }
  }, [navigate, setSearchQuery]);

  useEffect(() => {
    window.addEventListener('keydown', handleKeyDown);
    return () => window.removeEventListener('keydown', handleKeyDown);
  }, [handleKeyDown]);

  // System tray events: Rescan Library, Open project, Open AMXD
  useEffect(() => {
    // Only set up Tauri listeners if we're in Tauri environment
    if (typeof window === 'undefined' || !(window as any).__TAURI__) {
      return;
    }

    let offRescan: (() => void) | undefined;
    let offProject: (() => void) | undefined;
    let offAmxd: (() => void) | undefined;

    // Dynamically import Tauri API
    import('@tauri-apps/api/event').then(({ listen }) => {
      listen('tray-rescan-requested', () => {
        window.dispatchEvent(new CustomEvent('refresh-library'));
      }).then((off) => {
        offRescan = off;
      }).catch((err) => logger.warn('Failed to subscribe to event:', err));

      listen<number>('tray-open-project', (event) => {
        const id = event.payload;
        if (typeof id === 'number' && id > 0) {
          navigate(`/project/${id}`);
        }
      }).then((off) => {
        offProject = off;
      }).catch((err) => logger.warn('Failed to subscribe to event:', err));

      listen('tray-open-amxd', () => {
        navigate('/amxd');
      }).then((off) => {
        offAmxd = off;
      }).catch((err) => logger.warn('Failed to subscribe to event:', err));
    }).catch((err) => {
      logger.warn('Failed to set up Tauri event listeners:', err);
    });

    return () => {
      offRescan?.();
      offProject?.();
      offAmxd?.();
    };
  }, [navigate]);

  return (
    <div className="flex h-screen bg-bg-primary text-text-primary">
      {/* Sidebar */}
      <nav className="w-48 shrink-0 border-r border-border-default bg-bg-secondary flex flex-col">
        <div className="p-4 border-b border-border-default">
          <h1 className="text-sm font-bold tracking-wide text-text-primary font-brand">AbleFolder</h1>
          <p className="text-[10px] text-text-muted mt-0.5">{t.library.title}</p>
        </div>
        <div className="flex flex-col gap-1 p-2 flex-1">
          <NavLink
            to="/"
            end
            data-testid="nav-library"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#9835;</span> {t.nav.library}
          </NavLink>
          <NavLink
            to="/plugins"
            data-testid="nav-plugins"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#128268;</span> {t.nav.plugins}
          </NavLink>
          <NavLink
            to="/amxd"
            data-testid="nav-amxd"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#127929;</span> {t.nav.amxd}
          </NavLink>
          <NavLink
            to="/collections"
            data-testid="nav-collections"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#128194;</span> {t.nav.collections}
          </NavLink>
          <NavLink
            to="/wrapped"
            data-testid="nav-wrapped"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#128202;</span> {t.nav.wrapped}
          </NavLink>
          <NavLink
            to="/settings"
            data-testid="nav-settings"
            className={({ isActive }) =>
              `flex items-center gap-2 rounded-lg px-3 py-2 text-sm transition-colors ${
                isActive
                  ? 'bg-bg-elevated text-text-primary'
                  : 'text-text-secondary hover:bg-bg-elevated hover:text-text-primary'
              }`
            }
          >
            <span>&#9881;</span> {t.nav.settings}
          </NavLink>
        </div>
        <div className="p-3 border-t border-border-default space-y-1">
          <SyncIndicator />
          <LanguageSwitcher />
          <p className="text-[10px] text-text-muted">v1.0.0</p>
        </div>
      </nav>

      {/* Main content */}
      <div className="flex-1 flex flex-col overflow-hidden">
        <main className="flex-1 overflow-y-auto p-6">
          <Outlet />
        </main>
        {currentBounce && <AudioPlayer />}
      </div>
    </div>
  );
}

