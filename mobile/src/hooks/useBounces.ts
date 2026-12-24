import { useQuery } from '@tanstack/react-query';
import { getLocalRows } from '../lib/localDatabase';

export function useBounces(projectId: number) {
  return useQuery({
    queryKey: ['bounces', projectId],
    queryFn: async () => (await getLocalRows('bounces'))
      .filter((bounce) => bounce.project_id === projectId)
      .sort((a, b) => b.modified_time.localeCompare(a.modified_time)),
    enabled: projectId > 0,
  });
}
