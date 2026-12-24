import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getLocalRows, insertLocalRow, updateProjectTags } from '../lib/localDatabase';

export function useAllTags() {
  return useQuery({
    queryKey: ['tags'],
    queryFn: async () => (await getLocalRows('tags')).sort((a, b) => a.name.localeCompare(b.name)),
  });
}

export function useCreateTag() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (name: string) => insertLocalRow('tags', { name: name.trim() }),
    onSuccess: () => queryClient.invalidateQueries({ queryKey: ['tags'] }),
  });
}

export function useAddTagToProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ projectId, tagId }: { projectId: number; tagId: number }) => updateProjectTags(projectId, tagId, true),
    onSuccess: (_, { projectId }) => {
      queryClient.invalidateQueries({ queryKey: ['project', projectId] });
      queryClient.invalidateQueries({ queryKey: ['projects'] });
    },
  });
}

export function useRemoveTagFromProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ projectId, tagId }: { projectId: number; tagId: number }) => updateProjectTags(projectId, tagId, false),
    onSuccess: (_, { projectId }) => {
      queryClient.invalidateQueries({ queryKey: ['project', projectId] });
      queryClient.invalidateQueries({ queryKey: ['projects'] });
    },
  });
}
