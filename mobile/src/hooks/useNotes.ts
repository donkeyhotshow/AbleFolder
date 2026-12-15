import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { deleteLocalRow, getLocalRows, insertLocalRow, updateLocalRow } from '../lib/localDatabase';

export function useNotes(projectId: number) {
  return useQuery({
    queryKey: ['notes', projectId],
    queryFn: async () => (await getLocalRows('project_notes'))
      .filter((note) => note.project_id === projectId)
      .sort((a, b) => b.created_at.localeCompare(a.created_at)),
    enabled: projectId > 0,
  });
}

export function useCreateNote() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ projectId, content }: { projectId: number; content: string }) => {
      const now = new Date().toISOString();
      return insertLocalRow('project_notes', { project_id: projectId, content, created_at: now, updated_at: now });
    },
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['notes', projectId] }),
  });
}

export function useUpdateNote() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id, content }: { id: number; projectId: number; content: string }) =>
      updateLocalRow('project_notes', id, { content, updated_at: new Date().toISOString() }),
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['notes', projectId] }),
  });
}

export function useDeleteNote() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id }: { id: number; projectId: number }) => deleteLocalRow('project_notes', id),
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['notes', projectId] }),
  });
}
