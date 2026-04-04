import { useState } from 'react';
import { useQuery, useQueryClient } from '@tanstack/react-query';
import { useProjectPlugins, useProjectSamples } from '../../hooks/useProjectPlugins';
import { tauriInvoke } from '../../hooks/useTauriInvoke';
import { Button } from '../ui/Button';

interface PluginsTabProps {
  projectId: number;
}

const PLUGIN_TYPE_LABELS: Record<string, string> = {
  vst2: 'VST2',
  vst3: 'VST3',
  au: 'AU',
  max_for_live: 'Max for Live',
  unknown: 'Unknown',
};

export function PluginsTab({ projectId }: PluginsTabProps) {
  const queryClient = useQueryClient();
  const { data: plugins, isLoading: pluginsLoading } = useProjectPlugins(projectId);
  const { data: samples, isLoading: samplesLoading } = useProjectSamples(projectId);
  const { data: healthReport } = useQuery({
    queryKey: ['project_health_report', projectId],
    queryFn: () => tauriInvoke<{ missing_plugins: number; missing_samples: number; orphan_samples: number }>('get_project_health_report', { projectId }),
    enabled: projectId > 0,
  });
  const { data: amxdUsage } = useQuery({
    queryKey: ['project_amxd_usage', projectId],
    queryFn: () => tauriInvoke<Array<{ device_path: string; device_name: string; track_name: string; track_type: string; device_id: number | null }>>('get_project_amxd_usage', { projectId }),
    enabled: projectId > 0,
  });
  const [repairCandidates, setRepairCandidates] = useState<Array<{ path: string; filename: string; is_missing: boolean; candidates: string[] }> | null>(null);
  const [consolidating, setConsolidating] = useState(false);

  const missingCount = samples?.filter(s => s.is_missing).length ?? 0;
  const sortedSamples = samples ? [...samples].sort((a, b) => {
    if (a.is_missing === b.is_missing) return a.filename.localeCompare(b.filename);
    return a.is_missing ? -1 : 1;
  }) : [];

  const loadRepairCandidates = async () => {
    const list = await tauriInvoke<Array<{ path: string; filename: string; is_missing: boolean; candidates: string[] }>>('get_sample_repair_candidates', { projectId });
    setRepairCandidates(list);
  };

  const applyRepair = async (oldPath: string, newPath: string) => {
    await tauriInvoke('apply_sample_repair', { projectId, oldPath, newPath });
    queryClient.invalidateQueries({ queryKey: ['project_samples', projectId] });
    queryClient.invalidateQueries({ queryKey: ['project_health_report', projectId] });
    queryClient.invalidateQueries({ queryKey: ['project_detail', projectId] });
    setRepairCandidates(prev => prev?.filter(r => r.path !== oldPath) ?? null);
  };

  const runConsolidate = async () => {
    setConsolidating(true);
    try {
      await tauriInvoke('consolidate_project_samples', { projectId });
      queryClient.invalidateQueries({ queryKey: ['project_samples', projectId] });
    } finally {
      setConsolidating(false);
    }
  };

  return (
    <div className="space-y-6">
      {/* Health report */}
      {healthReport && (healthReport.missing_plugins > 0 || healthReport.missing_samples > 0 || healthReport.orphan_samples > 0) && (
        <section className="rounded-lg border border-amber-500/30 bg-amber-500/5 p-3">
          <h3 className="text-sm font-medium text-amber-400 mb-2">Health</h3>
          <ul className="text-xs text-text-secondary space-y-1">
            {healthReport.missing_plugins > 0 && <li>Missing plugins: {healthReport.missing_plugins}</li>}
            {healthReport.missing_samples > 0 && <li>Missing samples: {healthReport.missing_samples}</li>}
            {healthReport.orphan_samples > 0 && <li>Orphan files in Samples/: {healthReport.orphan_samples}</li>}
          </ul>
          <p className="text-[10px] text-text-muted mt-2">Rescan library and Plugin Library to refresh.</p>
        </section>
      )}

      {/* Plugins section */}
      <section>
        <div className="flex items-center gap-2 mb-3">
          <h3 className="text-sm font-medium text-text-primary">Plugins Used</h3>
          {plugins && plugins.length > 0 && (
            <span className="rounded-full bg-bg-surface px-2 py-0.5 text-[10px] text-text-secondary">
              {plugins.length}
            </span>
          )}
        </div>

        {pluginsLoading ? (
          <p className="text-sm text-text-muted">Loading...</p>
        ) : !plugins || plugins.length === 0 ? (
          <p className="text-sm text-text-muted">No plugins detected. Run a scan to parse .als files.</p>
        ) : (
          <div className="flex flex-wrap gap-1.5">
            {plugins.map((plugin, i) => (
              <span
                key={`${plugin.name}-${i}`}
                className={`inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs ${
                  plugin.installed ?? true
                    ? 'bg-bg-surface text-text-secondary'
                    : 'bg-amber-500/10 text-amber-300 border border-amber-500/40'
                }`}
                title={plugin.installed ?? true ? '' : 'Plugin not found in current system scan'}
              >
                <span className="text-text-muted text-[10px]">
                  {PLUGIN_TYPE_LABELS[plugin.plugin_type] ?? plugin.plugin_type}
                </span>
                {plugin.name}
                {(plugin.installed === false) && (
                  <span className="text-[9px] uppercase tracking-wide ml-1">Missing</span>
                )}
              </span>
            ))}
          </div>
        )}
      </section>

      {/* Max for Live devices */}
      {amxdUsage && amxdUsage.length > 0 && (
        <section>
          <h3 className="text-sm font-medium text-text-primary mb-2">Max for Live devices</h3>
          <div className="flex flex-wrap gap-1.5">
            {amxdUsage.map((u, i) => (
              <span
                key={`${u.device_path}-${u.track_name}-${i}`}
                className="inline-flex items-center gap-1.5 rounded-full px-2.5 py-1 text-xs bg-bg-surface text-text-secondary"
                title={`Track: ${u.track_name} (${u.track_type})`}
              >
                <span className="text-text-muted text-[10px]">{u.track_type}</span>
                {u.device_name}
              </span>
            ))}
          </div>
        </section>
      )}

      {/* Samples section */}
      <section>
        <div className="flex items-center gap-2 mb-3">
          <h3 className="text-sm font-medium text-text-primary">Samples</h3>
          {samples && samples.length > 0 && (
            <span className="rounded-full bg-bg-surface px-2 py-0.5 text-[10px] text-text-secondary">
              {samples.length}
            </span>
          )}
          {missingCount > 0 && (
            <span className="rounded-full bg-amber-500/20 px-2 py-0.5 text-[10px] text-amber-400">
              {missingCount} missing
            </span>
          )}
          <Button variant="secondary" size="sm" onClick={loadRepairCandidates} className="ml-2">
            Find repair candidates
          </Button>
          <Button variant="secondary" size="sm" onClick={runConsolidate} disabled={consolidating} className="ml-1">
            {consolidating ? '…' : 'Consolidate to Samples/'}
          </Button>
        </div>

        {repairCandidates && repairCandidates.some(r => r.is_missing && r.candidates.length > 0) && (
          <div className="rounded border border-border-default p-2 mb-3 space-y-2">
            <p className="text-xs font-medium text-text-secondary">Repair: pick a path for missing samples</p>
            {repairCandidates.filter(r => r.is_missing && r.candidates.length > 0).map((r, i) => (
              <div key={`${r.path}-${i}`} className="flex flex-wrap items-center gap-2 text-xs">
                <span className="text-amber-400 truncate max-w-[200px]">{r.filename}</span>
                {r.candidates.map((cand) => (
                  <button
                    key={cand}
                    type="button"
                    className="rounded bg-bg-elevated px-2 py-1 hover:bg-bg-surface text-text-primary"
                    onClick={() => applyRepair(r.path, cand)}
                  >
                    Use: {cand.split(/[/\\]/).pop()}
                  </button>
                ))}
              </div>
            ))}
          </div>
        )}

        {samplesLoading ? (
          <p className="text-sm text-text-muted">Loading...</p>
        ) : !samples || samples.length === 0 ? (
          <p className="text-sm text-text-muted">No samples detected. Run a scan to parse .als files.</p>
        ) : (
          <div className="space-y-1 max-h-[400px] overflow-y-auto">
            {sortedSamples.map((sample, i) => (
              <div
                key={`${sample.path}-${i}`}
                className={`flex items-center gap-2 rounded px-2 py-1.5 text-xs ${
                  sample.is_missing
                    ? 'bg-amber-500/10 text-amber-300'
                    : 'text-text-secondary'
                }`}
              >
                <span className="truncate flex-1 font-medium">{sample.filename}</span>
                {sample.is_missing && (
                  <span className="shrink-0 rounded bg-amber-500/30 px-1.5 py-0.5 text-[10px] font-medium text-amber-400">
                    NOT FOUND
                  </span>
                )}
                <span className="truncate max-w-[300px] text-text-muted text-[10px]" title={sample.path}>
                  {sample.path}
                </span>
              </div>
            ))}
          </div>
        )}
      </section>
    </div>
  );
}
