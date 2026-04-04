import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import { ProjectVersion } from '../types';

export function useProjectVersions(projectId: number) {
  return useQuery({
    queryKey: ['project_versions', projectId],
    queryFn: () => tauriInvoke<ProjectVersion[]>('get_project_versions', { id: projectId }),
  });
}

export function useCreateVersion(projectId: number) {
  const queryClient = useQueryClient();
  
  return useMutation({
    mutationFn: (message: string) => 
      tauriInvoke<string>('create_project_version', { id: projectId, message }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['project_versions', projectId] });
    },
  });
}
