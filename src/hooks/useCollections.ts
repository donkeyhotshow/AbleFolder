import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import type { Collection, Project } from '../types';

export function useCollections() {
  return useQuery({
    queryKey: ['collections'],
    queryFn: () => tauriInvoke<Collection[]>('get_collections'),
  });
}

export function useCollectionProjects(collectionId: number) {
  return useQuery({
    queryKey: ['collection_projects', collectionId],
    queryFn: () => tauriInvoke<Project[]>('get_collection_projects', { collectionId }),
    enabled: collectionId > 0,
  });
}

export function useCreateCollection() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: { name: string; description: string }) =>
      tauriInvoke<Collection>('create_collection', data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['collections'] });
    },
  });
}

export function useUpdateCollection() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: { id: number; name: string; description: string }) =>
      tauriInvoke<Collection>('update_collection', data),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['collections'] });
    },
  });
}

export function useDeleteCollection() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (id: number) => tauriInvoke<void>('delete_collection', { id }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['collections'] });
    },
  });
}

export function useAddProjectToCollection() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: { collectionId: number; projectId: number }) =>
      tauriInvoke<void>('add_project_to_collection', data),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: ['collection_projects', variables.collectionId] });
    },
  });
}

export function useRemoveProjectFromCollection() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (data: { collectionId: number; projectId: number }) =>
      tauriInvoke<void>('remove_project_from_collection', data),
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: ['collection_projects', variables.collectionId] });
    },
  });
}
