import { useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { useMissingSamples, useFixMissingSamples } from '../../hooks/useSmartFixer';
import { Button } from '../ui/Button';

interface SmartFixerCardProps {
  projectId: number;
}

export function SmartFixerCard({ projectId }: SmartFixerCardProps) {
  const { data: missingSamples, isLoading, error } = useMissingSamples(projectId);
  const fixSamples = useFixMissingSamples(projectId);
  const [successMsg, setSuccessMsg] = useState<string | null>(null);

  if (isLoading) {
    return (
      <div className="p-3 rounded-md border border-border-subtle bg-surface-subtle animate-pulse space-y-2">
        <div className="h-4 bg-border-subtle rounded w-1/2"></div>
        <div className="h-3 bg-border-subtle rounded w-3/4"></div>
      </div>
    );
  }

  if (error || !missingSamples) return null; // Don't show if error (e.g., no .als file)

  const missingCount = missingSamples.length;

  const handleFix = async () => {
    setSuccessMsg(null);
    const targetDir = await open({
      directory: true,
      multiple: false,
      title: 'Select Directory to Search for Missing Samples',
    });
    
    if (!targetDir) return;

    fixSamples.mutate(targetDir as string, {
      onSuccess: (fixedCount) => {
        setSuccessMsg(`Fixed ${fixedCount} sample paths!`);
        setTimeout(() => setSuccessMsg(null), 5000);
      }
    });
  };

  return (
    <div className="p-3 rounded-md border border-border-subtle bg-surface-subtle space-y-2">
      <div className="flex items-center justify-between">
        <h3 className="text-xs font-semibold text-text-primary">Media Links</h3>
        <span className={`text-[10px] px-1.5 py-0.5 rounded font-bold ${missingCount > 0 ? 'bg-red-500/20 text-red-400' : 'bg-green-500/20 text-green-400'}`}>
          {missingCount > 0 ? `${missingCount} MISSING` : 'HEALTHY'}
        </span>
      </div>
      
      {missingCount > 0 ? (
        <div className="space-y-2">
          <p className="text-xs text-text-secondary">
            Samples are missing from the project.
          </p>
          <Button 
            size="sm" 
            variant="danger" 
            onClick={handleFix}
            disabled={fixSamples.isPending}
            className="w-full"
          >
            {fixSamples.isPending ? 'Fixing...' : 'Scan & Fix Paths'}
          </Button>
        </div>
      ) : (
        <p className="text-xs text-text-secondary">
          All samples in the current Live Set are connected.
        </p>
      )}

      {successMsg && (
        <p className="text-[11px] text-green-400 font-medium">
          {successMsg}
        </p>
      )}
      
      {fixSamples.error && (
        <p className="text-[11px] text-red-400 font-medium break-all">
          Error: {String(fixSamples.error)}
        </p>
      )}
    </div>
  );
}
