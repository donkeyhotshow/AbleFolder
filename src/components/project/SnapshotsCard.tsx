import { useSnapshots, useRestoreSnapshot, useSetSnapshotMilestone } from '../../hooks/useSnapshots';
import { Button } from '../ui/Button';
import { useMemo } from 'react';

interface SnapshotsCardProps {
  projectId: number;
}

function formatDate(d: string) {
  try {
    return new Date(d).toLocaleString(undefined, { dateStyle: 'short', timeStyle: 'short' });
  } catch {
    return d;
  }
}

function formatSize(bytes?: number | null) {
  if (bytes == null) return '';
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  return `${(kb / 1024).toFixed(1)} MB`;
}

export function SnapshotsCard({ projectId }: SnapshotsCardProps) {
  const { data: snapshots = [], isLoading } = useSnapshots(projectId);
  const restore = useRestoreSnapshot(projectId);
  const milestone = useSetSnapshotMilestone(projectId);

  const list = useMemo(() => snapshots.slice(0, 10), [snapshots]);

  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/50 p-5">
      <h3 className="text-xs font-medium text-text-muted uppercase tracking-wider mb-2">Snapshots</h3>
      <p className="text-[10px] text-text-muted mb-3">
        Версии создаются при изменении .als (watcher). Restore перезапишет текущий set (делается .backup).
      </p>

      {isLoading ? (
        <div className="text-text-muted text-sm py-2">Loading…</div>
      ) : list.length === 0 ? (
        <div className="text-text-muted text-sm py-2">Нет снапшотов. Сохраните проект в Live.</div>
      ) : (
        <div className="space-y-2 max-h-56 overflow-auto pr-1">
          {list.map((s) => (
            <div key={s.id} className="flex items-center justify-between gap-2 text-xs border border-border-default rounded-md px-2 py-1.5">
              <div className="min-w-0 flex-1">
                <div className="truncate text-text-primary" title={s.snapshot_path}>
                  {formatDate(s.created_at)}
                  {s.is_milestone ? <span className="ml-2 text-brand-400">★</span> : null}
                </div>
                <div className="text-[10px] text-text-muted">
                  {formatSize(s.size_bytes)}
                </div>
              </div>
              <div className="flex gap-1 shrink-0">
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={milestone.isPending}
                  onClick={() => milestone.mutate({ snapshotId: s.id, isMilestone: !s.is_milestone })}
                  title={s.is_milestone ? 'Снять отметку' : 'Отметить как важный'}
                >
                  Flag
                </Button>
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={restore.isPending}
                  onClick={async () => {
                    const ok = confirm('Restore this snapshot? Current .als will be backed up.');
                    if (!ok) return;
                    const res = await restore.mutateAsync({ snapshotId: s.id, backupCurrent: true });
                    if (!res.success) alert(res.error || 'Restore failed');
                  }}
                  title="Restore"
                >
                  Restore
                </Button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

