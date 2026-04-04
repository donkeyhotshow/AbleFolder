import { useQuery } from '@tanstack/react-query';
import { tauriInvoke } from './useTauriInvoke';
import type { HealthOverview, HealthIssue } from '../types';

export function useHealthOverview() {
  return useQuery({
    queryKey: ['health', 'overview'],
    queryFn: () => tauriInvoke<HealthOverview>('get_health_dashboard_summary', {}),
  });
}

export function useHealthIssues() {
  return useQuery({
    queryKey: ['health', 'issues'],
    queryFn: () => tauriInvoke<HealthIssue[]>('get_health_issues_breakdown', {}),
  });
}

