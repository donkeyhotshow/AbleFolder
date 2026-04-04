import { useState, useMemo } from 'react';
import { 
  useSnapshots, 
  useRestoreSnapshot, 
  useSetSnapshotMilestone,
  useCreateSnapshot,
  useSnapshotDiff,
  SnapshotDiff 
} from '../../hooks/useSnapshots';
import { Button } from '../ui/Button';

interface SnapshotsHistoryTabProps {
  projectId: number;
}

function formatDate(d: string) {
  try {
    return new Date(d).toLocaleString(undefined, { 
      dateStyle: 'medium', 
      timeStyle: 'short' 
    });
  } catch {
    return d;
  }
}

function formatSize(bytes?: number | null) {
  if (bytes == null) return 'Unknown';
  const kb = bytes / 1024;
  if (kb < 1024) return `${kb.toFixed(1)} KB`;
  return `${(kb / 1024).toFixed(1)} MB`;
}

function formatTimeDiff(seconds: number) {
  const absSeconds = Math.abs(seconds);
  if (absSeconds < 60) return `${absSeconds}s`;
  if (absSeconds < 3600) return `${Math.floor(absSeconds / 60)}m`;
  if (absSeconds < 86400) return `${Math.floor(absSeconds / 3600)}h`;
  return `${Math.floor(absSeconds / 86400)}d`;
}

export function SnapshotsHistoryTab({ projectId }: SnapshotsHistoryTabProps) {
  const { data: snapshots = [], isLoading } = useSnapshots(projectId);
  const restore = useRestoreSnapshot(projectId);
  const milestone = useSetSnapshotMilestone(projectId);
  const createSnapshot = useCreateSnapshot(projectId);
  const diff = useSnapshotDiff();
  
  const [selectedForDiff, setSelectedForDiff] = useState<number[]>([]);
  const [showDiff, setShowDiff] = useState(false);
  const [diffResult, setDiffResult] = useState<SnapshotDiff | null>(null);
  const [creatingLabel, setCreatingLabel] = useState<string>('');
  const [showLabelInput, setShowLabelInput] = useState(false);

  const handleCreateSnapshot = async () => {
    if (!creatingLabel.trim()) {
      setShowLabelInput(false);
      await createSnapshot.mutateAsync({});
    } else {
      await createSnapshot.mutateAsync({ label: creatingLabel });
      setCreatingLabel('');
      setShowLabelInput(false);
    }
  };

  const toggleSelectForDiff = (id: number) => {
    setSelectedForDiff(prev => {
      if (prev.includes(id)) {
        return prev.filter(x => x !== id);
      }
      if (prev.length >= 2) {
        return [prev[1], id];
      }
      return [...prev, id];
    });
  };

  const handleCompare = async () => {
    if (selectedForDiff.length !== 2) return;
    const result = await diff.mutateAsync({
      snapshot1Id: selectedForDiff[0],
      snapshot2Id: selectedForDiff[1]
    });
    setDiffResult(result);
    setShowDiff(true);
  };

  const sortedSnapshots = useMemo(() => {
    return [...snapshots].sort((a, b) => 
      new Date(b.created_at).getTime() - new Date(a.created_at).getTime()
    );
  }, [snapshots]);

  if (isLoading) {
    return <div className="text-text-secondary">Loading snapshots...</div>;
  }

  return (
    <div className="space-y-4">
      {/* Header with create button */}
      <div className="flex items-center justify-between">
        <div>
          <h2 className="text-lg font-semibold text-text-primary">Project History</h2>
          <p className="text-sm text-text-secondary">
            {snapshots.length} snapshot{snapshots.length !== 1 ? 's' : ''} • Auto-created when .als changes
          </p>
        </div>
        <div className="flex gap-2">
          {selectedForDiff.length === 2 && (
            <Button 
              variant="secondary"
              onClick={handleCompare}
              disabled={diff.isPending}
            >
              {diff.isPending ? 'Comparing...' : 'Compare Selected'}
            </Button>
          )}
          {showLabelInput ? (
            <div className="flex gap-2">
              <input
                type="text"
                placeholder="Label (optional)"
                value={creatingLabel}
                onChange={(e) => setCreatingLabel(e.target.value)}
                className="px-3 py-2 rounded-md border border-border-default bg-bg-primary text-text-primary text-sm"
                onKeyDown={(e) => e.key === 'Enter' && handleCreateSnapshot()}
              />
              <Button 
                variant="primary"
                onClick={handleCreateSnapshot}
                disabled={createSnapshot.isPending}
              >
                {createSnapshot.isPending ? 'Creating...' : 'Save'}
              </Button>
              <Button 
                variant="secondary"
                onClick={() => {
                  setShowLabelInput(false);
                  setCreatingLabel('');
                }}
              >
                Cancel
              </Button>
            </div>
          ) : (
            <Button 
              variant="primary"
              onClick={() => setShowLabelInput(true)}
            >
              Create Snapshot
            </Button>
          )}
        </div>
      </div>

      {/* Diff Result Modal */}
      {showDiff && diffResult && (
        <div className="border border-border-default rounded-lg p-4 bg-bg-elevated">
          <div className="flex items-center justify-between mb-4">
            <h3 className="font-semibold text-text-primary">Snapshot Comparison</h3>
            <Button variant="secondary" size="sm" onClick={() => setShowDiff(false)}>
              Close
            </Button>
          </div>
          
          <div className="grid grid-cols-2 gap-4 mb-4">
            <div className="text-center p-3 rounded-md bg-bg-subtle">
              <div className="text-xs text-text-muted">Snapshot 1</div>
              <div className="text-sm font-medium text-text-primary">{formatDate(diffResult.created_at1)}</div>
              <div className="text-xs text-text-secondary">{formatSize(diffResult.size1_bytes)}</div>
            </div>
            <div className="text-center p-3 rounded-md bg-bg-subtle">
              <div className="text-xs text-text-muted">Snapshot 2</div>
              <div className="text-sm font-medium text-text-primary">{formatDate(diffResult.created_at2)}</div>
              <div className="text-xs text-text-secondary">{formatSize(diffResult.size2_bytes)}</div>
            </div>
          </div>

          <div className="space-y-3">
            {/* Size delta */}
            <div className="flex items-center justify-between text-sm">
              <span className="text-text-secondary">Size change:</span>
              <span className={diffResult.size_delta_bytes >= 0 ? 'text-red-400' : 'text-green-400'}>
                {diffResult.size_delta_bytes >= 0 ? '+' : ''}{formatSize(diffResult.size_delta_bytes)}
              </span>
            </div>

            {/* Time difference */}
            <div className="flex items-center justify-between text-sm">
              <span className="text-text-secondary">Time difference:</span>
              <span className="text-text-primary">{formatTimeDiff(diffResult.time_diff_seconds)}</span>
            </div>

            {/* Track changes */}
            <div className="border-t border-border-subtle pt-3">
              <div className="text-xs font-medium text-text-muted mb-2">Track Changes</div>
              <div className="grid grid-cols-2 gap-2 text-sm">
                <div>
                  <span className="text-text-secondary">Audio: </span>
                  {diffResult.audio_tracks_added > 0 && <span className="text-green-400">+{diffResult.audio_tracks_added} </span>}
                  {diffResult.audio_tracks_removed > 0 && <span className="text-red-400">-{diffResult.audio_tracks_removed}</span>}
                  {diffResult.audio_tracks_added === 0 && diffResult.audio_tracks_removed === 0 && 
                    <span className="text-text-muted">No change</span>}
                </div>
                <div>
                  <span className="text-text-secondary">MIDI: </span>
                  {diffResult.midi_tracks_added > 0 && <span className="text-green-400">+{diffResult.midi_tracks_added} </span>}
                  {diffResult.midi_tracks_removed > 0 && <span className="text-red-400">-{diffResult.midi_tracks_removed}</span>}
                  {diffResult.midi_tracks_added === 0 && diffResult.midi_tracks_removed === 0 && 
                    <span className="text-text-muted">No change</span>}
                </div>
              </div>
            </div>

            {/* Plugin changes */}
            <div className="border-t border-border-subtle pt-3">
              <div className="text-xs font-medium text-text-muted mb-2">Plugin Changes</div>
              {diffResult.plugins_added.length > 0 && (
                <div className="mb-2">
                  <span className="text-text-secondary text-xs">Added: </span>
                  <span className="text-green-400 text-xs">{diffResult.plugins_added.join(', ')}</span>
                </div>
              )}
              {diffResult.plugins_removed.length > 0 && (
                <div>
                  <span className="text-text-secondary text-xs">Removed: </span>
                  <span className="text-red-400 text-xs">{diffResult.plugins_removed.join(', ')}</span>
                </div>
              )}
              {diffResult.plugins_added.length === 0 && diffResult.plugins_removed.length === 0 && (
                <span className="text-text-muted text-xs">No plugin changes</span>
              )}
            </div>
          </div>
        </div>
      )}

      {/* Snapshots list */}
      {sortedSnapshots.length === 0 ? (
        <div className="text-center py-12 text-text-secondary">
          <p className="mb-2">No snapshots yet</p>
          <p className="text-sm">Snapshots are automatically created when you save your project in Ableton Live</p>
        </div>
      ) : (
        <div className="space-y-2">
          {sortedSnapshots.map((snapshot, index) => (
            <div 
              key={snapshot.id} 
              className={`flex items-center gap-4 p-4 rounded-lg border ${
                selectedForDiff.includes(snapshot.id) 
                  ? 'border-brand-500 bg-brand-900/20' 
                  : 'border-border-default bg-bg-elevated hover:bg-bg-elevated/80'
              } transition-colors`}
            >
              {/* Selection checkbox for diff */}
              <input
                type="checkbox"
                checked={selectedForDiff.includes(snapshot.id)}
                onChange={() => toggleSelectForDiff(snapshot.id)}
                className="w-4 h-4 rounded border-border-default"
                title="Select for comparison"
              />

              {/* Timeline indicator */}
              <div className="flex flex-col items-center">
                <div className={`w-3 h-3 rounded-full ${snapshot.is_milestone ? 'bg-brand-400' : 'bg-brand-700'}`} />
                {index < sortedSnapshots.length - 1 && (
                  <div className="w-0.5 h-full bg-border-subtle mt-1" />
                )}
              </div>

              {/* Snapshot info */}
              <div className="flex-1 min-w-0">
                <div className="flex items-center gap-2">
                  <span className="text-text-primary font-medium">
                    {formatDate(snapshot.created_at)}
                  </span>
                  {snapshot.is_milestone && (
                    <span className="px-2 py-0.5 text-xs rounded-full bg-brand-900 text-brand-400">
                      Milestone
                    </span>
                  )}
                  {snapshot.label && (
                    <span className="px-2 py-0.5 text-xs rounded-full bg-bg-subtle text-text-secondary">
                      {snapshot.label}
                    </span>
                  )}
                </div>
                <div className="text-sm text-text-secondary">
                  {formatSize(snapshot.size_bytes)}
                </div>
              </div>

              {/* Actions */}
              <div className="flex gap-2 shrink-0">
                <Button
                  size="sm"
                  variant="secondary"
                  disabled={milestone.isPending}
                  onClick={() => milestone.mutate({ 
                    snapshotId: snapshot.id, 
                    isMilestone: !snapshot.is_milestone 
                  })}
                >
                  {snapshot.is_milestone ? 'Unmark' : 'Milestone'}
                </Button>
                <Button
                  size="sm"
                  variant="primary"
                  disabled={restore.isPending}
                  onClick={async () => {
                    const ok = confirm('Restore this snapshot? Current .als will be backed up.');
                    if (!ok) return;
                    const res = await restore.mutateAsync({ snapshotId: snapshot.id, backupCurrent: true });
                    if (!res.success) alert(res.error || 'Restore failed');
                  }}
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
