import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import type { LiveInstallation } from '../types';

export function useLiveInstallations() {
  return useQuery({
    queryKey: ['live-installations'],
    queryFn: () => tauriInvoke<LiveInstallation[]>('get_live_installations'),
  });
}

export function useScanLiveInstallations() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: () => tauriInvoke<LiveInstallation[]>('scan_live_installations'),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['live-installations'] });
      qc.invalidateQueries({ queryKey: ['settings'] });
    },
  });
}

export function useSetDefaultLiveInstallation() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => tauriInvoke<void>('set_default_live_installation', { id }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['live-installations'] });
      qc.invalidateQueries({ queryKey: ['settings'] });
    },
  });
}
