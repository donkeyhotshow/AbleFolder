import { useQuery } from '@tanstack/react-query';
import { getLocalRows } from '../lib/localDatabase';

export function useSpotifyReferences(projectId: number) {
  return useQuery({
    queryKey: ['spotify_references', projectId],
    queryFn: async () => (await getLocalRows('spotify_references'))
      .filter((reference) => reference.project_id === projectId)
      .sort((a, b) => b.created_at.localeCompare(a.created_at)),
    enabled: projectId > 0,
  });
}
