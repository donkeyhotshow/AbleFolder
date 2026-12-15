import { useQuery } from '@tanstack/react-query';
import { getLocalRows } from '../lib/localDatabase';

export function useSessions(projectId: number) {
  return useQuery({
    queryKey: ['sessions', projectId],
    queryFn: async () => (await getLocalRows('sessions'))
      .filter((session) => session.project_id === projectId)
      .sort((a, b) => b.started_at.localeCompare(a.started_at)),
    enabled: projectId > 0,
  });
}
