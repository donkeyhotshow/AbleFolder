import { useQuery, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from '../hooks/useTauriInvoke';
import { Button } from '../components/ui/Button';

const FORMAT_LABELS: Record<string, string> = {
  vst2: 'VST2',
  vst3: 'VST3',
  au: 'AU',
};

export function PluginsLibraryView() {
  const queryClient = useQueryClient();
  const { data: plugins, isLoading } = useQuery({
    queryKey: ['installed_plugins'],
    queryFn: () => tauriInvoke<Array<{ id: number; name: string; vendor: string | null; format: string; path: string | null; is_installed: boolean }>>('get_installed_plugins'),
  });

  const { data: usageStats } = useQuery({
    queryKey: ['plugin_usage_stats'],
    queryFn: () => tauriInvoke<Array<{ name: string; plugin_type: string; usage_count: number }>>('get_plugin_usage_stats'),
  });

  const getUsageCount = (name: string, type: string) => {
    return usageStats?.find((s) => s.name === name && s.plugin_type === type)?.usage_count ?? 0;
  };

  const rescan = async () => {
    await tauriInvoke('scan_installed_plugins');
    queryClient.invalidateQueries({ queryKey: ['installed_plugins'] });
    queryClient.invalidateQueries({ queryKey: ['project_plugins'] });
    queryClient.invalidateQueries({ queryKey: ['plugin_usage_stats'] });
  };

  // Sort plugins: installed first, then by usage count
  const sortedPlugins = [...(plugins ?? [])].sort((a, b) => {
    if (a.is_installed !== b.is_installed) return a.is_installed ? -1 : 1;
    const usageA = getUsageCount(a.name, a.format);
    const usageB = getUsageCount(b.name, b.format);
    return usageB - usageA;
  });

  return (
    <div data-testid="plugins-view" className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-text-primary">Plugin Library</h1>
        <Button variant="secondary" onClick={rescan}>Rescan plugins</Button>
      </div>
      <p className="text-sm text-text-muted">
        Installed VST2/VST3 plugins detected on this system. Usage stats are aggregated from all scanned projects.
      </p>
      {isLoading ? (
        <p className="text-text-muted">Loading...</p>
      ) : !plugins?.length ? (
        <p className="text-text-muted">No plugins in registry. Click Rescan to scan default VST folders.</p>
      ) : (
        <div className="rounded-lg border border-border-default overflow-hidden">
          <table className="w-full text-sm">
            <thead className="bg-bg-secondary text-text-secondary text-left">
              <tr>
                <th className="px-4 py-2 font-medium">Format</th>
                <th className="px-4 py-2 font-medium">Name</th>
                <th className="px-4 py-2 font-medium">Usage</th>
                <th className="px-4 py-2 font-medium">Status</th>
                <th className="px-4 py-2 font-medium">Path</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border-default">
              {sortedPlugins.map((p) => {
                const usage = getUsageCount(p.name, p.format);
                return (
                  <tr key={`${p.format}-${p.name}`} className="text-text-primary hover:bg-bg-surface/30">
                    <td className="px-4 py-2">{FORMAT_LABELS[p.format] ?? p.format}</td>
                    <td className="px-4 py-2 font-medium">{p.name}</td>
                    <td className="px-4 py-2">
                      <span className={`px-2 py-0.5 rounded-full text-[10px] uppercase font-bold ${usage > 0 ? 'bg-brand-500/20 text-brand-400' : 'bg-bg-elevated text-text-muted'}`}>
                        {usage} projects
                      </span>
                    </td>
                    <td className="px-4 py-2">
                      {p.is_installed ? (
                        <span className="text-green-500 text-xs">Installed</span>
                      ) : (
                        <span className="text-amber-500 text-xs">Not found</span>
                      )}
                    </td>
                    <td className="px-4 py-2 truncate max-w-[200px] text-text-muted" title={p.path ?? ''}>{p.path ?? '—'}</td>
                  </tr>
                );
              })}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
