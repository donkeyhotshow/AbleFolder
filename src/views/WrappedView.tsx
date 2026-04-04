import { useMemo, useState } from 'react';
import { useWrappedStats } from '../hooks/useWrapped';

function monthLabel(month: string) {
  const map: Record<string, string> = {
    '01': 'Jan', '02': 'Feb', '03': 'Mar', '04': 'Apr', '05': 'May', '06': 'Jun',
    '07': 'Jul', '08': 'Aug', '09': 'Sep', '10': 'Oct', '11': 'Nov', '12': 'Dec',
  };
  return map[month] ?? month;
}

export function WrappedView() {
  const currentYear = useMemo(() => new Date().getFullYear(), []);
  const [year, setYear] = useState<number>(currentYear);
  const { data, isLoading, error } = useWrappedStats(year);

  return (
    <div className="max-w-4xl space-y-6">
      <div className="flex items-center justify-between gap-3">
        <div>
          <h2 className="text-xl font-semibold">Wrapped</h2>
          <p className="text-xs text-text-muted">Your year in music projects.</p>
        </div>
        <div className="flex items-center gap-2">
          <label className="text-xs text-text-secondary">Year</label>
          <input
            className="w-24 rounded border border-border-default bg-bg-elevated/40 px-2 py-1 text-sm"
            type="number"
            value={year}
            onChange={(e) => setYear(Number(e.target.value))}
            min={2000}
            max={currentYear}
          />
        </div>
      </div>

      {isLoading && (
        <div className="text-sm text-text-secondary">Loading…</div>
      )}
      {error && (
        <div className="text-sm text-red-400">Failed to load Wrapped stats.</div>
      )}

      {data && (
        <div className="space-y-6">
          <div className="grid grid-cols-2 md:grid-cols-4 gap-3">
            <StatCard label="Projects created" value={String(data.projects_created)} />
            <StatCard label="Total hours" value={`${Math.round(data.total_hours * 10) / 10}h`} />
            <StatCard
              label="Most productive month"
              value={data.most_productive_month ? monthLabel(data.most_productive_month.month) : '--'}
            />
            <StatCard label="Projects done" value={String(data.projects_done)} />
          </div>

          <Section title="Top plugins" items={data.top_plugins} />
          <Section title="Top keys" items={data.top_keys} />
          <Section title="Top AMXD devices" items={data.top_amxd} />
          <Section title="BPM distribution" items={data.bpm_distribution} />
        </div>
      )}
    </div>
  );
}

function StatCard({ label, value }: { label: string; value: string }) {
  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/50 p-3">
      <div className="text-[10px] text-text-muted">{label}</div>
      <div className="text-2xl font-mono font-bold text-text-primary">{value}</div>
    </div>
  );
}

function Section({ title, items }: { title: string; items: { name: string; count: number }[] }) {
  return (
    <div className="rounded-lg border border-border-default bg-bg-elevated/30 p-4">
      <h3 className="text-sm font-medium text-text-secondary mb-3">{title}</h3>
      {items.length === 0 ? (
        <div className="text-xs text-text-muted">No data yet.</div>
      ) : (
        <div className="space-y-2">
          {items.map((it) => (
            <div key={it.name} className="flex items-center justify-between gap-3">
              <div className="text-sm text-text-primary truncate">{it.name}</div>
              <div className="text-xs font-mono text-text-secondary">{it.count}</div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}

