import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { deleteLocalRow, getLocalRows, insertLocalRow, updateLocalRow } from '../lib/localDatabase';
import type { TaskCategory } from '../types';

export function useTasks(projectId: number) {
  return useQuery({
    queryKey: ['tasks', projectId],
    queryFn: async () => (await getLocalRows('tasks'))
      .filter((task) => task.project_id === projectId)
      .sort((a, b) => a.category.localeCompare(b.category) || a.created_at.localeCompare(b.created_at)),
    enabled: projectId > 0,
  });
}

export function useCreateTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ projectId, title, category }: { projectId: number; title: string; category: TaskCategory }) => {
      const now = new Date().toISOString();
      return insertLocalRow('tasks', {
        project_id: projectId,
        title,
        category,
        done: false,
        linked_marker_id: null,
        linked_timestamp_seconds: null,
        created_at: now,
        updated_at: now,
      });
    },
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['tasks', projectId] }),
  });
}

export function useUpdateTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async ({ id, done, title }: { id: number; projectId: number; done?: boolean; title?: string }) => {
      const updates: { done?: boolean; title?: string; updated_at: string } = { updated_at: new Date().toISOString() };
      if (done !== undefined) updates.done = done;
      if (title !== undefined) updates.title = title;
      return updateLocalRow('tasks', id, updates);
    },
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['tasks', projectId] }),
  });
}

export function useDeleteTask() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: ({ id }: { id: number; projectId: number }) => deleteLocalRow('tasks', id),
    onSuccess: (_, { projectId }) => queryClient.invalidateQueries({ queryKey: ['tasks', projectId] }),
  });
}
