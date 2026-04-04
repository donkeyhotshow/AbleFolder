import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';

export interface MissingSampleInfo {
  original_path: string;
  filename: string;
}

export function useMissingSamples(projectId: number) {
  return useQuery({
    queryKey: ['missing_samples', projectId],
    queryFn: () => tauriInvoke<MissingSampleInfo[]>('scan_missing_samples', { id: projectId }),
  });
}

export function useFixMissingSamples(projectId: number) {
  const queryClient = useQueryClient();
  
  return useMutation({
    mutationFn: (searchDir: string) => 
      tauriInvoke<number>('fix_missing_samples_cmd', { id: projectId, searchDir }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['missing_samples', projectId] });
    },
  });
}
