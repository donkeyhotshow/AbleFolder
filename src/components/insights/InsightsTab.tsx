import { useMemo } from 'react';
import { useMarkers } from '../../hooks/useMarkers';
import { useTasks } from '../../hooks/useTasks';
import { useNotes } from '../../hooks/useNotes';
import { useLink } from '../../hooks/useLink';
import { useProjectPlugins } from '../../hooks/useProjectPlugins';
import { SessionTimer } from '../project/SessionTimer';
import { SessionHistory } from '../project/SessionHistory';
import { parseTimestamp } from '../../lib/utils';
import type { Project, Bounce, Session } from '../../types';

interface InsightsTabProps {
  project: Project;
  bounces: Bounce[];
  sessions: Session[];
}

export function InsightsTab({ project, bounces, sessions }: InsightsTabProps) {
  const { data: markers = [] } = useMarkers(project.id);
  const { data: tasks = [] } = useTasks(project.id);
  const { data: notes = [] } = useNotes(project.id);
  const { data: link } = useLink();
  const { data: plugins = [], isLoading: pluginsLoading } = useProjectPlugins(project.id);

  const momentum = useMemo(() => {
    const now = Date.now();

    // Days since last worked on
    const daysSinceWorked = project.last_worked_on
      ? Math.floor((now - parseTimestamp(project.last_worked_on).getTime()) / 86400000)
      : null;

    // Days since last bounce
    const latestBounce = bounces[0];
    const daysSinceBounce = latestBounce
      ? Math.floor((now - parseTimestamp(latestBounce.modified_time).getTime()) / 86400000)
      : null;

    // Bounce count
    const bounceCount = bounces.length;

    // Total session time
    const totalSessionSeconds = sessions
      .filter((s) => s.duration_seconds)
      .reduce((sum, s) => sum + (s.duration_seconds ?? 0), 0);
    const totalHours = Math.round((totalSessionSeconds / 3600) * 10) / 10;

    return { daysSinceWorked, daysSinceBounce, bounceCount, totalHours };
  }, [project, bounces, sessions]);

  const health = useMemo(() => ({
    hasBounce: bounces.length > 0,
    hasMarkersOrNotes: markers.length > 0 || notes.length > 0,
    hasTasks: tasks.length > 0,
    hasArtwork: !!project.artwork_path,
    hasMissingDeps: project.has_missing_deps,
    isDuplicate: project.is_duplicate,
  }), [bounces, markers, tasks, notes, project]);

  const healthLevel = useMemo(() => {
    const raw = (project.health_level || '').toLowerCase();
    switch (raw) {
      case 'excellent':
        return {
          label: 'Excellent',
          description: 'Well-documented, active project with bounce, notes and tags.',
          color: 'bg-emerald-500/15 text-emerald-400 border-emerald-500/40',
        };
      case 'good':
        return {
          label: 'Good',
          description: 'Mostly healthy: minor gaps in tags, notes or recency.',
          color: 'bg-sky-500/15 text-sky-400 border-sky-500/40',
        };
      case 'fair':
        return {
          label: 'Fair',
          description: 'Needs attention: missing bounce, notes, tags or getting old.',
          color: 'bg-amber-500/15 text-amber-400 border-amber-500/40',
        };
      case 'poor':
        return {
          label: 'Poor',
          description: 'High risk: missing deps, very old or duplicate project.',
          color: 'bg-red-500/15 text-red-400 border-red-500/40',
        };
      default:
        return {
          label: project.health_level || 'Unknown',
          description: 'Health score not yet calculated for this project.',
          color: 'bg-bg-elevated/60 text-text-secondary border-border-default',
        };
    }
  }, [project.health_level]);

  return (
    <div className="space-y-6">
      {/* Momentum Widget */}
      <div>
        <h3 className="text-sm font-medium text-text-secondary mb-3">Momentum</h3>
        <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
          <StatCard
            label="Days since work"
            value={momentum.daysSinceWorked != null ? `${momentum.daysSinceWorked}d` : '--'}
            color={momentum.daysSinceWorked != null && momentum.daysSinceWorked <= 7 ? 'text-green-400' : 'text-orange-400'}
          />
          <StatCard
            label="Days since bounce"
            value={momentum.daysSinceBounce != null ? `${momentum.daysSinceBounce}d` : '--'}
            color={momentum.daysSinceBounce != null && momentum.daysSinceBounce <= 14 ? 'text-green-400' : 'text-orange-400'}
          />
          <StatCard
            label="Bounces"
            value={String(momentum.bounceCount)}
            color="text-brand-400"
          />
          <StatCard
            label="Total session time"
            value={`${momentum.totalHours}h`}
            color="text-purple-400"
          />
        </div>
      </div>

      {/* Health Indicators */}
      <div>
        <h3 className="text-sm font-medium text-text-secondary mb-3">Health</h3>
        <div className="grid grid-cols-2 md:grid-cols-3 gap-2 mb-3">
          <HealthRow label="Has bounce" ok={health.hasBounce} />
          <HealthRow label="Has markers/notes" ok={health.hasMarkersOrNotes} />
          <HealthRow label="Has tasks" ok={health.hasTasks} />
          <HealthRow label="Has artwork" ok={health.hasArtwork} />
          <HealthRow label="No missing deps" ok={!health.hasMissingDeps} />
          <HealthRow label="Not duplicate" ok={!health.isDuplicate} />
        </div>
        <div className="flex items-center gap-2 text-xs text-text-secondary">
          <span className="font-semibold">Score:</span>
          <span className="text-sm font-mono text-text-primary">{project.health_score}</span>
          <span
            className={`px-2 py-0.5 rounded-full border text-[11px] uppercase tracking-wide ${healthLevel.color}`}
            title={healthLevel.description}
          >
            {healthLevel.label}
          </span>
        </div>
      </div>

      {/* Plugins Summary */}
      <div>
        <h3 className="text-sm font-medium text-text-secondary mb-3">Plugins</h3>
        <PluginsSummary plugins={plugins} loading={pluginsLoading} />
      </div>

      {/* Session Timer + History */}
      <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
        <SessionTimer projectId={project.id} projectName={project.name} />
        <SessionHistory sessions={sessions} />
      </div>

      {/* Link Status */}
      <div>
        <h3 className="text-sm font-medium text-text-secondary mb-3">Ableton Link</h3>
        <div className="rounded-lg border border-border-default bg-bg-elevated/40 p-3 flex flex-wrap items-center gap-3">
          <span
            className={`inline-flex items-center gap-2 rounded-full px-2 py-0.5 text-[11px] border ${
              link?.active
                ? 'border-green-500/40 text-green-400 bg-green-500/10'
                : 'border-border-default text-text-muted bg-bg-surface/40'
            }`}
          >
            <span className={`h-2 w-2 rounded-full ${link?.active ? 'bg-green-400' : 'bg-text-muted'}`} />
            {link?.status ?? 'offline'}
          </span>
          <span className="text-xs text-text-secondary">BPM: <span className="font-mono">{link ? Math.round(link.bpm) : '--'}</span></span>
          <span className="text-xs text-text-secondary">Peers: <span className="font-mono">{link?.peers ?? 0}</span></span>
          <span className="text-xs text-text-secondary">Latency: <span className="font-mono">{link?.latency_ms ?? 0}ms</span></span>
        </div>
      </div>
    </div>
  );
}

function StatCard({ label, value, color }: { label: string; value: string; color: string }) {
  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/50 p-3 text-center">
      <p className={`text-2xl font-mono font-bold ${color}`}>{value}</p>
      <p className="text-[10px] text-text-muted mt-1">{label}</p>
    </div>
  );
}

function HealthRow({ label, ok }: { label: string; ok: boolean }) {
  return (
    <div className="flex items-center gap-2 rounded px-3 py-2 bg-bg-elevated/30">
      {ok ? (
        <svg className="h-4 w-4 text-green-400" fill="currentColor" viewBox="0 0 24 24">
          <path d="M9 16.17L4.83 12l-1.42 1.41L9 19 21 7l-1.41-1.41z" />
        </svg>
      ) : (
        <svg className="h-4 w-4 text-red-400" fill="currentColor" viewBox="0 0 24 24">
          <path d="M19 6.41L17.59 5 12 10.59 6.41 5 5 6.41 10.59 12 5 17.59 6.41 19 12 13.41 17.59 19 19 17.59 13.41 12z" />
        </svg>
      )}
      <span className="text-xs text-text-secondary">{label}</span>
    </div>
  );
}

function PluginsSummary({
  plugins,
  loading,
}: {
  plugins: import('../../types').PluginInfo[];
  loading: boolean;
}) {
  if (loading) {
    return (
      <div className="rounded-lg border border-border-default bg-bg-elevated/40 p-3 text-xs text-text-secondary">
        Loading plugins…
      </div>
    );
  }

  if (!plugins || plugins.length === 0) {
    return (
      <div className="rounded-lg border border-border-default bg-bg-elevated/40 p-3 text-xs text-text-secondary">
        No plugin usage detected for this project yet.
      </div>
    );
  }

  const total = plugins.length;
  const missing = plugins.filter((p) => !p.installed).length;

  const byType = new Map<string, number>();
  const byFormat = new Map<string, number>();

  for (const p of plugins) {
    const t = p.plugin_type || 'unknown';
    byType.set(t, (byType.get(t) ?? 0) + 1);

    const f = (p as any).format ?? 'unknown';
    byFormat.set(f, (byFormat.get(f) ?? 0) + 1);
  }

  const topEntries = (m: Map<string, number>, limit: number) =>
    Array.from(m.entries())
      .sort((a, b) => b[1] - a[1] || a[0].localeCompare(b[0]))
      .slice(0, limit);

  const topTypes = topEntries(byType, 3);
  const topFormats = topEntries(byFormat, 3);

  const missingList = plugins
    .filter((p) => !p.installed)
    .map((p) => `[${p.plugin_type}] ${p.name}`);

  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/40 p-3 space-y-3">
      <div className="grid grid-cols-2 md:grid-cols-4 gap-3 text-xs">
        <div>
          <div className="text-[10px] uppercase tracking-wide text-text-muted mb-1">Total</div>
          <div className="text-sm font-mono text-text-primary">{total}</div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-wide text-text-muted mb-1">Missing</div>
          <div className="text-sm font-mono text-red-400">{missing}</div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-wide text-text-muted mb-1">Top types</div>
          <div className="text-[11px] text-text-secondary">
            {topTypes.length === 0
              ? '--'
              : topTypes.map(([k, v]) => `${k} (${v})`).join(', ')}
          </div>
        </div>
        <div>
          <div className="text-[10px] uppercase tracking-wide text-text-muted mb-1">Top formats</div>
          <div className="text-[11px] text-text-secondary">
            {topFormats.length === 0
              ? '--'
              : topFormats.map(([k, v]) => `${k} (${v})`).join(', ')}
          </div>
        </div>
      </div>

      {missingList.length > 0 && (
        <div>
          <div className="text-[10px] uppercase tracking-wide text-text-muted mb-1">
            Missing plugins (sample)
          </div>
          <ul className="text-[11px] text-text-secondary space-y-0.5 max-h-28 overflow-y-auto">
            {missingList.slice(0, 10).map((line) => (
              <li key={line}>{line}</li>
            ))}
            {missingList.length > 10 && (
              <li className="text-[10px] text-text-muted">
                +{missingList.length - 10} more…
              </li>
            )}
          </ul>
        </div>
      )}
    </div>
  );
}
