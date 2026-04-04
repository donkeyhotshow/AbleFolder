import { useNavigate } from 'react-router-dom';
import { useHealthOverview, useHealthIssues } from '../hooks/useHealth';
import { LoadingSkeleton } from '../components/ui/LoadingSkeleton';
import { Button } from '../components/ui/Button';
import { useLibraryStore } from '../stores/libraryStore';

export function HealthDashboardView() {
  const navigate = useNavigate();
  const resetFilters = useLibraryStore((s) => s.resetFilters);
  const toggleSmartFilter = useLibraryStore((s) => s.toggleSmartFilter);
  const { data: overview, isLoading: loadingOverview } = useHealthOverview();
  const { data: issues, isLoading: loadingIssues } = useHealthIssues();

  if (loadingOverview || loadingIssues) {
    return <LoadingSkeleton />;
  }

  if (!overview) {
    return (
      <div className="p-6">
        <h1 className="text-2xl font-bold font-brand mb-4">Library Health</h1>
        <p className="text-sm text-text-secondary">No projects in library yet.</p>
      </div>
    );
  }

  const groupedIssues =
    issues?.reduce<Record<string, typeof issues>>((acc, issue) => {
      if (!acc[issue.issue_type]) acc[issue.issue_type] = [];
      acc[issue.issue_type].push(issue);
      return acc;
    }, {}) ?? {};

  const showDuplicatesInLibrary = () => {
    resetFilters();
    toggleSmartFilter('duplicates');
    navigate('/');
  };

  return (
    <div className="p-6 space-y-8">
      <div className="flex items-center justify-between gap-4">
        <div>
          <h1 className="text-2xl font-bold font-brand">Library Health</h1>
          <p className="text-sm text-text-secondary">
            Overview of missing dependencies, samples and other issues across your projects.
          </p>
        </div>
        <Button variant="secondary" onClick={() => navigate('/')}>
          Back to Library
        </Button>
      </div>

      <section>
        <h2 className="text-sm font-medium text-text-secondary mb-3">Overview</h2>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          <MetricCard label="Projects" value={overview.total_projects} />
          <MetricCard label="Healthy" value={overview.healthy_projects} />
          <MetricCard label="With issues" value={overview.projects_with_issues} />
          <MetricCard label="Missing deps" value={overview.projects_missing_deps} />
          <MetricCard label="No bounce" value={overview.projects_without_bounce} />
          <MetricCard label="Duplicates" value={overview.projects_with_duplicates} onClick={showDuplicatesInLibrary} />
          <MetricCard label="Missing samples" value={overview.missing_samples} />
          <MetricCard label="Missing plugins" value={overview.missing_plugins} />
        </div>
      </section>

      <section>
        <h2 className="text-sm font-medium text-text-secondary mb-3">Issues</h2>
        {issues && issues.length === 0 ? (
          <div className="rounded-lg border border-border-default bg-bg-elevated/40 px-4 py-6 text-sm text-text-secondary">
            No issues detected. Your library looks healthy.
          </div>
        ) : (
          <div className="space-y-4">
            {Object.entries(groupedIssues).map(([issueType, list]) => (
              <div key={issueType} className="rounded-lg border border-border-default bg-bg-elevated/40">
                <div className="flex items-center justify-between px-4 py-2 border-b border-border-subtle">
                  <span className="text-xs font-semibold uppercase tracking-wide text-text-secondary">
                    {issueType.replace(/_/g, ' ')}
                  </span>
                  <div className="flex items-center gap-2">
                    {issueType === 'duplicates' ? (
                      <Button variant="secondary" size="sm" onClick={showDuplicatesInLibrary}>
                        View in Library
                      </Button>
                    ) : null}
                    <span className="text-xs text-text-muted">{list.length} project(s)</span>
                  </div>
                </div>
                <ul className="divide-y divide-border-subtle">
                  {list.map((issue) => (
                    <li
                      key={`${issue.issue_type}-${issue.project_id}`}
                      className="px-4 py-2 flex items-center justify-between gap-4 cursor-pointer hover:bg-bg-surface/30 transition-colors"
                      onClick={() =>
                        issue.issue_type === 'duplicates'
                          ? showDuplicatesInLibrary()
                          : navigate(`/project/${issue.project_id}`)
                      }
                      title="Open project"
                    >
                      <div className="flex flex-col">
                        <span className="text-sm font-medium text-text-primary">{issue.project_name}</span>
                        <span className="text-xs text-text-secondary">{issue.message}</span>
                      </div>
                      <span
                        className={`text-[10px] px-2 py-0.5 rounded-full uppercase tracking-wide border ${
                          issue.severity === 'error'
                            ? 'border-red-500/40 text-red-400 bg-red-500/10'
                            : issue.severity === 'warning'
                            ? 'border-amber-500/40 text-amber-300 bg-amber-500/10'
                            : 'border-border-default text-text-muted bg-bg-surface/40'
                        }`}
                      >
                        {issue.severity}
                      </span>
                    </li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}

function MetricCard({ label, value, onClick }: { label: string; value: number; onClick?: () => void }) {
  return (
    <div
      className={`rounded-lg border border-border-default bg-bg-elevated/50 px-3 py-3 ${
        onClick ? 'cursor-pointer hover:bg-bg-elevated/70 transition-colors' : ''
      }`}
      onClick={onClick}
      role={onClick ? 'button' : undefined}
      tabIndex={onClick ? 0 : undefined}
      onKeyDown={(e) => {
        if (!onClick) return;
        if (e.key === 'Enter' || e.key === ' ') onClick();
      }}
    >
      <p className="text-xs text-text-muted">{label}</p>
      <p className="mt-1 text-xl font-mono font-bold text-brand-400">{value}</p>
    </div>
  );
}

