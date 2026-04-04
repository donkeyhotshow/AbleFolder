import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';

export interface ProjectSnapshot {
  id: number;
  project_id: number;
  snapshot_path: string;
  created_at: string;
  size_bytes?: number | null;
  label?: string | null;
  is_milestone: boolean;
}

export interface SnapshotDiff {
  snapshot1_id: number;
  snapshot2_id: number;
  size1_bytes: number;
  size2_bytes: number;
  size_delta_bytes: number;
  created_at1: string;
  created_at2: string;
  time_diff_seconds: number;
  plugins_added: string[];
  plugins_removed: string[];
  audio_tracks_added: number;
  audio_tracks_removed: number;
  midi_tracks_added: number;
  midi_tracks_removed: number;
}

export function useSnapshots(projectId: number) {
  return useQuery({
    queryKey: ['snapshots', projectId],
    queryFn: () => tauriInvoke<ProjectSnapshot[]>('snapshots_list', { projectId }),
    enabled: projectId > 0,
  });
}

export function useSetSnapshotMilestone(projectId: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { snapshotId: number; isMilestone: boolean }) =>
      tauriInvoke<boolean>('snapshots_set_milestone', args),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['snapshots', projectId] });
    },
  });
}

export function useRestoreSnapshot(projectId: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { snapshotId: number; backupCurrent?: boolean }) =>
      tauriInvoke<{ success: boolean; error?: string | null }>('snapshots_restore', args),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['snapshots', projectId] });
      queryClient.invalidateQueries({ queryKey: ['project', projectId] });
    },
  });
}

export function useCreateSnapshot(projectId: number) {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: (args: { label?: string }) =>
      tauriInvoke<ProjectSnapshot | null>('snapshots_create_by_project_id', { projectId, ...args }),
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['snapshots', projectId] });
    },
  });
}

export function useSnapshotDiff() {
  return useMutation({
    mutationFn: (args: { snapshot1Id: number; snapshot2Id: number }) =>
      tauriInvoke<SnapshotDiff>('snapshots_diff', args),
  });
}

