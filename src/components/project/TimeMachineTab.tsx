import { useState } from 'react';
import { useProjectVersions, useCreateVersion } from '../../hooks/useTimeMachine';
import { Button } from '../ui/Button';
import { format } from 'date-fns';

interface TimeMachineTabProps {
  projectId: number;
}

export function TimeMachineTab({ projectId }: TimeMachineTabProps) {
  const { data: versions = [], isLoading } = useProjectVersions(projectId);
  const createVersion = useCreateVersion(projectId);
  const [message, setMessage] = useState('');

  const handleCommit = () => {
    if (!message.trim()) return;
    createVersion.mutate(message, {
      onSuccess: () => setMessage(''),
    });
  };

  if (isLoading) return <div className="text-text-muted">Loading history...</div>;

  return (
    <div className="space-y-6">
      <div className="bg-bg-surface p-4 rounded-lg border border-border-default space-y-3">
        <h3 className="text-sm font-semibold text-text-primary">Create Manual Snapshot</h3>
        <p className="text-xs text-text-secondary">
          Store a permanent version of your current project state (uncompressed XML).
        </p>
        <div className="flex gap-2">
          <input
            value={message}
            onChange={(e) => setMessage(e.target.value)}
            placeholder="What changed? (e.g. Added vocals, Finalized bass)"
            className="flex-1 rounded border border-border-default bg-bg-elevated px-3 py-1.5 text-sm"
          />
          <Button 
            onClick={handleCommit} 
            disabled={createVersion.isPending || !message.trim()}
          >
            {createVersion.isPending ? 'Saving...' : 'Snap!'}
          </Button>
        </div>
      </div>

      <div className="space-y-2">
        <h3 className="text-xs font-medium text-text-secondary uppercase tracking-wider px-1">History</h3>
        <div className="space-y-1">
          {versions.length === 0 ? (
            <p className="text-sm text-text-muted italic px-1">No snapshots yet.</p>
          ) : (
            versions.map((v) => (
              <div 
                key={v.hash} 
                className="flex items-center justify-between p-3 rounded-md bg-bg-elevated/50 border border-border-subtle group hover:border-brand-500/50 transition-colors"
              >
                <div className="min-w-0">
                  <div className="text-sm font-medium text-text-primary truncate">{v.message}</div>
                  <div className="text-[10px] text-text-muted flex gap-2">
                    <span>{format(new Date(v.timestamp * 1000), 'MMM d, HH:mm')}</span>
                    <span className="font-mono opacity-50 uppercase">{v.hash.substring(0, 7)}</span>
                  </div>
                </div>
                <button className="opacity-0 group-hover:opacity-100 px-2 py-1 text-[10px] font-bold text-brand-400 hover:text-brand-300 transition-opacity">
                  RESTORE
                </button>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
