import React, { useEffect } from 'react';
import ReactDOM from 'react-dom/client';
import { RouterProvider } from 'react-router-dom';
import { QueryClient, QueryClientProvider, useQueryClient } from '@tanstack/react-query';
import { router } from './routes';
import { LicenseGate } from './components/license/LicenseGate';
import './index.css';
import { logger } from './lib/logger';
import { ErrorBoundary } from './components/ErrorBoundary';

const queryClient = new QueryClient({
  defaultOptions: {
    queries: {
      retry: 1,
      staleTime: 30000,
    },
  },
});

function LibraryChangeListener() {
  const queryClient = useQueryClient();

  useEffect(() => {
    // Only set up Tauri listeners if we're in Tauri environment
    if (typeof window === 'undefined' || !(window as any).__TAURI__) {
      return;
    }

    let unlisten: (() => void) | undefined;
    let unlistenAls: (() => void) | undefined;

    // Dynamically import Tauri APIs
    Promise.all([
      import('@tauri-apps/api/event'),
      import('./hooks/useTauriInvoke')
    ]).then(([{ listen }, { tauriInvoke }]) => {
      listen('library-changed', () => {
        queryClient.invalidateQueries({ queryKey: ['projects'] });
      }).then((off) => {
        unlisten = off;
      }).catch((err) => {
        logger.warn('Failed to subscribe to library-changed event', err);
      });

      // Phase 4: create snapshot on .als change (best-effort)
      listen<string>('als-file-changed', (event) => {
        const setPath = event.payload;
        if (!setPath) return;
        tauriInvoke('snapshots_create_for_set_path', { setPath }).catch((err) => logger.warn('Failed to create snapshot:', err));
        // Refresh any open project pages lazily
        queryClient.invalidateQueries({ queryKey: ['projects'] });
      }).then((off) => {
        unlistenAls = off;
      }).catch((err) => {
        logger.warn('Failed to subscribe to als-file-changed event', err);
      });
    }).catch((err) => {
      logger.warn('Failed to set up Tauri event listeners:', err);
    });

    return () => {
      if (unlisten) {
        unlisten();
      }
      if (unlistenAls) {
        unlistenAls();
      }
    };
  }, [queryClient]);

  return null;
}

ReactDOM.createRoot(document.getElementById('root') as HTMLElement).render(
  <React.StrictMode>
    <ErrorBoundary>
    <QueryClientProvider client={queryClient}>
      <LicenseGate>
        <LibraryChangeListener />
        <RouterProvider router={router} />
      </LicenseGate>
    </QueryClientProvider>
      </ErrorBoundary>
  </React.StrictMode>
);
