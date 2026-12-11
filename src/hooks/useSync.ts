import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';

export interface SyncStatus {
  enabled: boolean;
  pending_push: number;
  last_push_at: string | null;
  last_pull_at: string | null;
}

export function useSyncStatus() {
  return useQuery<SyncStatus>({
    queryKey: ['sync-status'],
    queryFn: () => tauriInvoke<SyncStatus>('get_sync_status'),
    refetchInterval: 10_000, // Poll every 10s
    staleTime: 5_000,
  });
}

export function useTriggerSync() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: () => tauriInvoke('trigger_sync'),
    onSuccess: () => {
      // Refetch sync status after triggering
      queryClient.invalidateQueries({ queryKey: ['sync-status'] });
    },
  });
}
