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

  const rescan = async () => {
    await tauriInvoke('scan_installed_plugins');
    queryClient.invalidateQueries({ queryKey: ['installed_plugins'] });
    queryClient.invalidateQueries({ queryKey: ['project_plugins'] });
  };

  return (
    <div data-testid="plugins-view" className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-text-primary">Plugin Library</h1>
        <Button variant="secondary" onClick={rescan}>Rescan plugins</Button>
      </div>
      <p className="text-sm text-text-muted">
        Installed VST2/VST3 plugins detected on this system. Rescan after installing new plugins.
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
                <th className="px-4 py-2 font-medium">Path</th>
                <th className="px-4 py-2 font-medium">Status</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border-default">
              {plugins.map((p) => (
                <tr key={`${p.format}-${p.name}`} className="text-text-primary">
                  <td className="px-4 py-2">{FORMAT_LABELS[p.format] ?? p.format}</td>
                  <td className="px-4 py-2 font-medium">{p.name}</td>
                  <td className="px-4 py-2 truncate max-w-[300px] text-text-muted" title={p.path ?? ''}>{p.path ?? '—'}</td>
                  <td className="px-4 py-2">
                    {p.is_installed ? (
                      <span className="text-green-500 text-xs">Installed</span>
                    ) : (
                      <span className="text-amber-500 text-xs">Not found</span>
                    )}
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
