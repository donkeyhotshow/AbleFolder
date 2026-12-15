import { useQuery } from '@tanstack/react-query';
import { getLocalRows } from '../lib/localDatabase';

export function useMarkers(projectId: number) {
  return useQuery({
    queryKey: ['markers', projectId],
    queryFn: async () => (await getLocalRows('markers'))
      .filter((marker) => marker.project_id === projectId)
      .sort((a, b) => a.timestamp_seconds - b.timestamp_seconds),
    enabled: projectId > 0,
  });
}
