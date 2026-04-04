import { useEffect } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';

export interface LinkStatus {
  bpm: number;
  peers: number;
  active: boolean;
  status: 'idle' | 'waiting' | 'connected' | 'offline' | 'error' | string;
  latency_ms: number;
}

export function useLink() {
  const queryClient = useQueryClient();

  const query = useQuery({
    queryKey: ['link-status'],
    queryFn: () => tauriInvoke<LinkStatus>('get_link_status'),
    refetchInterval: 30000, // Fallback polling
  });

  useEffect(() => {
    // Only set up Tauri listeners if we're in Tauri environment
    if (typeof window === 'undefined' || !(window as any).__TAURI__) {
      return;
    }

    let unlisten: Promise<() => void> | undefined;

    // Dynamically import Tauri API
    import('@tauri-apps/api/event').then(({ listen }) => {
      unlisten = listen<LinkStatus>('link-status', (event) => {
        queryClient.setQueryData(['link-status'], event.payload);
      });
    }).catch((err) => {
      console.warn('Failed to set up Link status listener:', err);
    });

    return () => {
      if (unlisten) {
        unlisten.then((f) => f()).catch(() => {});
      }
    };
  }, [queryClient]);

  return query;
}
