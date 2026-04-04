import { useQuery } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';

export interface OutdatedBouncesAnalysis {
  project_id: number;
  newest_set_modified_time?: string | null;
  total_files: number;
  outdated_count: number;
  examples: Array<{ name: string; warning?: string | null }>;
}

export function useOutdatedBounces(projectId: number) {
  return useQuery({
    queryKey: ['outdated-bounces', projectId],
    queryFn: () => tauriInvoke<OutdatedBouncesAnalysis>('analyze_outdated_bounces', { projectId }),
    enabled: projectId > 0,
    staleTime: 60_000,
  });
}

