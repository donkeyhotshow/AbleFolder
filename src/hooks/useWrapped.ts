import { useQuery } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import type { WrappedStats } from '../types';

export function useWrappedStats(year: number) {
  return useQuery({
    queryKey: ['wrapped', year],
    queryFn: async () => tauriInvoke<WrappedStats>('get_wrapped_stats', { year }),
    staleTime: 5 * 60 * 1000,
    retry: 1,
  });
}

