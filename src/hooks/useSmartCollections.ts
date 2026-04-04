import { useMutation, useQuery, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import type { Project, ProjectFilters, SmartCollection } from '../types';

export function useSmartCollections() {
  return useQuery({
    queryKey: ['smart-collections'],
    queryFn: () => tauriInvoke<SmartCollection[]>('get_smart_collections'),
  });
}

export function useCreateSmartCollection() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (args: { name: string; rules: ProjectFilters; isPinned?: boolean }) =>
      tauriInvoke<SmartCollection>('create_smart_collection', {
        name: args.name,
        rules: args.rules,
        isPinned: args.isPinned ?? false,
      }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['smart-collections'] });
      qc.invalidateQueries({ queryKey: ['projects'] });
    },
  });
}

export function useDeleteSmartCollection() {
  const qc = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => tauriInvoke<void>('delete_smart_collection', { id }),
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ['smart-collections'] });
      qc.invalidateQueries({ queryKey: ['projects'] });
    },
  });
}

export function useEvaluateSmartCollection(id: number | null) {
  return useQuery({
    queryKey: ['smart-collection-eval', id],
    enabled: !!id,
    queryFn: () => tauriInvoke<Project[]>('evaluate_smart_collection', { id: id as number }),
  });
}
