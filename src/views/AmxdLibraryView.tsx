import { useQuery, useQueryClient } from '@tanstack/react-query';
import { tauriInvoke } from '../hooks/useTauriInvoke';
import { Button } from '../components/ui/Button';
import { logger } from '../lib/logger';

interface AmxdDevice {
  id: number;
  name: string;
  path: string;
  device_type: string;
  is_frozen: boolean;
  param_count: number;
  description: string | null;
  tags: string | null;
  rating: number | null;
  notes: string | null;
  file_modified_at: number | null;
  last_scanned_at: number | null;
  has_missing_deps: boolean;
  is_favorite: boolean;
  usage_count: number | null;
}

interface ScanResult {
  scanned: number;
  added: number;
  updated: number;
  errors: number;
}

export function AmxdLibraryView() {
  const queryClient = useQueryClient();
  const { data: devices, isLoading } = useQuery({
    queryKey: ['amxd_devices'],
    queryFn: () => tauriInvoke<AmxdDevice[]>('get_amxd_devices'),
  });

  const rescan = async () => {
    const result = await tauriInvoke<ScanResult>('scan_amxd_library');
    queryClient.invalidateQueries({ queryKey: ['amxd_devices'] });
    queryClient.invalidateQueries({ queryKey: ['project_detail'] });
    if (result?.errors && result.errors > 0) {
      logger.warn('AMXD scan had errors:', result);
    }
  };

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-text-primary">Max for Live devices (AMXD)</h1>
        <Button variant="secondary" onClick={rescan}>Rescan library</Button>
      </div>
      <p className="text-sm text-text-muted">
        Scan folders for .amxd files. Add paths in Settings (key <code className="bg-bg-elevated px-1 rounded">amxd_scan_paths</code>, JSON array of folder paths, e.g. your User Library).
      </p>
      {isLoading ? (
        <p className="text-text-muted">Loading...</p>
      ) : !devices?.length ? (
        <p className="text-text-muted">No devices in catalog. Set amxd_scan_paths in Settings and click Rescan.</p>
      ) : (
        <div className="rounded-lg border border-border-default overflow-hidden">
          <table className="w-full text-sm">
            <thead className="bg-bg-secondary text-text-secondary text-left">
              <tr>
                <th className="px-4 py-2 font-medium">Name</th>
                <th className="px-4 py-2 font-medium">Type</th>
                <th className="px-4 py-2 font-medium">Params</th>
                <th className="px-4 py-2 font-medium">Frozen</th>
                <th className="px-4 py-2 font-medium">Used in</th>
                <th className="px-4 py-2 font-medium">Path</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-border-default">
              {devices.map((d) => (
                <tr key={d.id} className="text-text-primary">
                  <td className="px-4 py-2 font-medium">{d.name}</td>
                  <td className="px-4 py-2">{d.device_type}</td>
                  <td className="px-4 py-2">{d.param_count}</td>
                  <td className="px-4 py-2">{d.is_frozen ? 'Yes' : '—'}</td>
                  <td className="px-4 py-2">{d.usage_count ?? 0} projects</td>
                  <td className="px-4 py-2 truncate max-w-[280px] text-text-muted" title={d.path}>{d.path}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </div>
  );
}
