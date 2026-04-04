import { useOutdatedBounces } from '../../hooks/useOutdatedBounces';

interface OutdatedBouncesCardProps {
  projectId: number;
}

export function OutdatedBouncesCard({ projectId }: OutdatedBouncesCardProps) {
  const { data, isLoading } = useOutdatedBounces(projectId);

  if (isLoading || !data || data.outdated_count === 0) return null;

  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/50 p-5">
      <h3 className="text-xs font-medium text-warning uppercase tracking-wider mb-2">Outdated bounces</h3>
      <p className="text-[10px] text-text-muted mb-2">
        {data.outdated_count} export file(s) older than the latest .als set. Consider re-exporting.
      </p>
      <div className="space-y-1">
        {data.examples.slice(0, 5).map((e, i) => (
          // eslint-disable-next-line react/no-array-index-key
          <p key={i} className="text-[11px] text-text-secondary truncate" title={e.warning || e.name}>
            {e.name}{e.warning ? ` — ${e.warning}` : ''}
          </p>
        ))}
      </div>
    </div>
  );
}

