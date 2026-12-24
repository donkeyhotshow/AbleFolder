import { useState, useEffect } from 'react';
import { useQuery } from '@tanstack/react-query';
import { open } from '@tauri-apps/plugin-dialog';
import { Button } from '../components/ui/Button';
import { Input } from '../components/ui/Input';
import { Toggle } from '../components/ui/Toggle';
import { Select } from '../components/ui/Select';
import { useSettings, useUpdateSettings, getSettingValue } from '../hooks/useSettings';
import { useScanLibrary, useRefreshLibrary, useDiscoverProjects, useImportProjects } from '../hooks/useProjects';
import { useLiveInstallations, useScanLiveInstallations, useSetDefaultLiveInstallation } from '../hooks/useLiveInstallations';
import { useSoundCloudAuthStatus, useSoundCloudLogout } from '../hooks/useSoundCloud';
import { CloudSyncSection } from '../components/settings/CloudSyncSection';
import { LicenseSettings } from '../components/license/LicenseSettings';
import { IS_MAC, MOD_KEY_LABEL } from '../lib/platform';
import type { DiscoveredProject } from '../types';
import { tauriInvoke } from '../hooks/useTauriInvoke';

export function SettingsView() {
  const { data: settings, isLoading } = useSettings();
  const updateSettings = useUpdateSettings();
  const scanLibrary = useScanLibrary();
  const refreshLibrary = useRefreshLibrary();
  const discoverProjects = useDiscoverProjects();
  const importProjects = useImportProjects();

  const [rootFolder, setRootFolder] = useState('');
  const [abletonPath, setAbletonPath] = useState('');
  const [bounceFolderName, setBounceFolderName] = useState('Bounces');
  const [scanOnLaunch, setScanOnLaunch] = useState(true);
  const [randomProjectMode, setRandomProjectMode] = useState('preview');
  const [scPublicUpload, setScPublicUpload] = useState(false);
  const [saved, setSaved] = useState(false);
  const [oscEnabled, setOscEnabled] = useState(false);
  const [oscHost, setOscHost] = useState('127.0.0.1');
  const [oscPort, setOscPort] = useState('9000');
  const [oscTempo, setOscTempo] = useState('128');
  const [oscBusy, setOscBusy] = useState(false);
  const [oscMessage, setOscMessage] = useState<string | null>(null);
  const liveInstallations = useLiveInstallations();
  const scanLive = useScanLiveInstallations();
  const setDefaultLive = useSetDefaultLiveInstallation();

  // Import checklist state
  const [discoveredList, setDiscoveredList] = useState<DiscoveredProject[]>([]);
  const [selectedPaths, setSelectedPaths] = useState<Set<string>>(new Set());

  useEffect(() => {
    if (settings) {
      setRootFolder(getSettingValue(settings, 'root_folder'));
      setAbletonPath(getSettingValue(settings, 'ableton_exe_path'));
      setBounceFolderName(getSettingValue(settings, 'bounce_folder_name') || 'Bounces');
      setScanOnLaunch(getSettingValue(settings, 'scan_on_launch') !== 'false');
      setRandomProjectMode(getSettingValue(settings, 'random_project_mode') || 'preview');
      setScPublicUpload(getSettingValue(settings, 'soundcloud_public_upload') === 'true');
      setOscEnabled(getSettingValue(settings, 'experimental_osc_enabled') === 'true');
      setOscHost(getSettingValue(settings, 'osc_host') || '127.0.0.1');
      setOscPort(getSettingValue(settings, 'osc_port') || '9000');
    }
  }, [settings]);

  const pickRootFolder = async () => {
    const selected = await open({ directory: true, multiple: false, title: 'Select Root Project Folder' });
    if (selected) {
      const folder = selected as string;
      setRootFolder(folder);
      // Auto-save the root folder immediately so the user doesn't have to click Save
      await updateSettings.mutateAsync([
        { key: 'root_folder', value: folder },
      ]);
      // Full scan to discover and import all projects
      scanLibrary.mutate();
    }
  };

  const pickAbletonExe = async () => {
    const selected = await open({
      multiple: false,
      title: IS_MAC ? 'Select Ableton Live Application' : 'Select Ableton Live Executable',
      filters: IS_MAC ? undefined : [{ name: 'Executable', extensions: ['exe'] }],
      // On macOS, .app bundles are directories — use directory picker
      directory: IS_MAC,
    });
    if (selected) {
      const exe = selected as string;
      setAbletonPath(exe);
      // Auto-save so the user doesn't have to click Save
      await updateSettings.mutateAsync([
        { key: 'ableton_exe_path', value: exe },
      ]);
    }
  };

  const handleSave = async () => {
    await updateSettings.mutateAsync([
      { key: 'root_folder', value: rootFolder },
      { key: 'ableton_exe_path', value: abletonPath },
      { key: 'bounce_folder_name', value: bounceFolderName },
      { key: 'scan_on_launch', value: scanOnLaunch.toString() },
      { key: 'random_project_mode', value: randomProjectMode },
      { key: 'soundcloud_public_upload', value: scPublicUpload.toString() },
      { key: 'experimental_osc_enabled', value: oscEnabled.toString() },
      { key: 'osc_host', value: oscHost },
      { key: 'osc_port', value: oscPort },
    ]);
    setSaved(true);
    setTimeout(() => setSaved(false), 2000);
  };

  const handleDiscover = async () => {
    const results = await discoverProjects.mutateAsync();
    setDiscoveredList(results);
    setSelectedPaths(new Set(results.map((p) => p.path)));
  };

  const handleImport = () => {
    const selected = discoveredList.filter((p) => selectedPaths.has(p.path));
    if (selected.length === 0) return;
    importProjects.mutate(selected, {
      onSuccess: () => {
        // Remove imported items from checklist
        setDiscoveredList((prev) => prev.filter((p) => !selectedPaths.has(p.path)));
        setSelectedPaths(new Set());
      },
    });
  };

  const togglePath = (path: string) => {
    setSelectedPaths((prev) => {
      const next = new Set(prev);
      if (next.has(path)) next.delete(path);
      else next.add(path);
      return next;
    });
  };

  const runOsc = async (kind: 'play' | 'stop' | 'tempo' | 'click-on' | 'click-off') => {
    const port = Number(oscPort);
    if (!port || port < 1 || port > 65535) {
      setOscMessage('Invalid OSC port');
      return;
    }
    setOscBusy(true);
    setOscMessage(null);
    try {
      if (kind === 'play') {
        await tauriInvoke('osc_play', { host: oscHost, port });
      } else if (kind === 'stop') {
        await tauriInvoke('osc_stop', { host: oscHost, port });
      } else if (kind === 'tempo') {
        const bpm = Number(oscTempo);
        if (!bpm || bpm <= 0) throw new Error('Invalid BPM');
        await tauriInvoke('osc_set_tempo', { host: oscHost, port, bpm });
      } else if (kind === 'click-on') {
        await tauriInvoke('osc_toggle_click', { host: oscHost, port, enabled: true });
      } else {
        await tauriInvoke('osc_toggle_click', { host: oscHost, port, enabled: false });
      }
      setOscMessage(`OSC ${kind} sent`);
    } catch (err) {
      setOscMessage(err instanceof Error ? err.message : 'OSC command failed');
    } finally {
      setOscBusy(false);
    }
  };

  if (isLoading) {
    return <div className="text-text-secondary">Loading settings...</div>;
  }

  const noRootFolder = !getSettingValue(settings, 'root_folder');
  const selectedCount = selectedPaths.size;

  return (
    <div data-testid="settings-view" className="max-w-2xl">
      <h2 className="text-xl font-semibold mb-6">Settings</h2>

      {noRootFolder && (
        <div className="mb-6 rounded-lg border border-brand-500/30 bg-brand-500/10 p-4">
          <p className="text-sm text-brand-300">
            Welcome! Set your root project folder below to get started. This is the folder that contains your Ableton project directories.
          </p>
        </div>
      )}

      <div className="space-y-6">
        {/* License */}
        <div>
          <h3 className="text-sm font-medium text-text-secondary mb-3">License</h3>
          <LicenseSettings />
        </div>

        <div className="border-t border-border-default" />

        {/* Root Folder */}
        <div>
          <label className="block text-sm font-medium text-text-secondary mb-1">Root Project Folder</label>
          <div className="flex gap-2">
            <input
              readOnly
              value={rootFolder}
              placeholder="Select your root project folder..."
              className="flex-1 rounded-lg border border-border-default bg-bg-elevated px-3 py-2 text-sm text-text-primary placeholder-text-muted"
            />
            <Button variant="secondary" onClick={pickRootFolder}>Browse</Button>
          </div>
          <p className="mt-1 text-xs text-text-muted">
            The folder containing your Ableton project directories (or genre subfolders).
          </p>
        </div>

        {/* Ableton Exe Path */}
        <div>
          <label className="block text-sm font-medium text-text-secondary mb-1">
            {IS_MAC ? 'Ableton Live Application' : 'Ableton Live Executable'}
          </label>
          <div className="flex gap-2">
            <input
              readOnly
              value={abletonPath}
              placeholder={IS_MAC ? 'Select Ableton Live .app...' : 'Select Ableton Live .exe...'}
              className="flex-1 rounded-lg border border-border-default bg-bg-elevated px-3 py-2 text-sm text-text-primary placeholder-text-muted"
            />
            <Button variant="secondary" onClick={pickAbletonExe}>Browse</Button>
          </div>
        </div>

        {/* Live Installations */}
        <div className="border-t border-border-default pt-6">
          <div className="flex items-center justify-between mb-2">
            <h3 className="text-sm font-medium text-text-secondary">Ableton Live Installations</h3>
            <Button
              variant="secondary"
              size="sm"
              onClick={() => scanLive.mutate()}
              disabled={scanLive.isPending}
            >
              {scanLive.isPending ? 'Scanning...' : 'Scan'}
            </Button>
          </div>
          <p className="text-xs text-text-muted mb-3">
            Auto-detected installations. Selecting default also updates launch path fallback.
          </p>
          {liveInstallations.isLoading ? (
            <p className="text-xs text-text-muted">Loading installations...</p>
          ) : (liveInstallations.data?.length ?? 0) === 0 ? (
            <p className="text-xs text-text-muted">
              No installations found yet. Use Scan or keep manual path above.
            </p>
          ) : (
            <div className="space-y-2">
              {liveInstallations.data?.map((item) => (
                <label
                  key={item.id}
                  className="flex items-center justify-between rounded border border-border-default bg-bg-elevated/40 px-3 py-2"
                >
                  <div className="min-w-0">
                    <p className="text-sm text-text-primary truncate">{item.version}</p>
                    <p className="text-[11px] text-text-muted truncate">{item.install_path}</p>
                  </div>
                  <input
                    type="radio"
                    name="live-default"
                    checked={item.is_default}
                    onChange={() => setDefaultLive.mutate(item.id)}
                  />
                </label>
              ))}
            </div>
          )}
        </div>

        {/* Bounce Folder Name */}
        <Input
          label="Bounce Subfolder Name"
          value={bounceFolderName}
          onChange={(e) => setBounceFolderName(e.target.value)}
          placeholder="Bounces"
        />

        {/* Refresh on Launch */}
        <Toggle
          label="Refresh on Launch"
          checked={scanOnLaunch}
          onChange={setScanOnLaunch}
          description="Automatically refresh metadata for existing projects when the app starts."
        />

        {/* Random Project Behavior */}
        <div>
          <Select
            label="Random Project Behavior"
            value={randomProjectMode}
            onChange={(e) => setRandomProjectMode(e.target.value)}
            options={[
              { value: 'preview', label: 'Preview — Play latest bounce for 30s' },
              { value: 'ableton', label: 'Open directly in Ableton Live' },
            ]}
          />
          <p className="mt-1 text-xs text-text-muted">
            What happens when you click the Random button or press {MOD_KEY_LABEL}+Shift+R.
          </p>
        </div>

        {/* SoundCloud */}
        <div className="border-t border-border-default pt-6">
          <h3 className="text-sm font-medium text-text-secondary mb-3">SoundCloud</h3>
          <SoundCloudSection scPublicUpload={scPublicUpload} setScPublicUpload={setScPublicUpload} />
        </div>

        {/* Cloud Sync */}
        <div className="border-t border-border-default pt-6">
          <CloudSyncSection />
        </div>

        {/* Save Button */}
        <div className="flex items-center gap-3 pt-2">
          <Button onClick={handleSave} disabled={updateSettings.isPending}>
            {updateSettings.isPending ? 'Saving...' : 'Save Settings'}
          </Button>
          {saved && <span className="text-sm text-green-400">Settings saved!</span>}
        </div>

        {/* Experimental OSC */}
        <div className="border-t border-border-default pt-6">
          <h3 className="text-sm font-medium text-text-secondary mb-2">Experiments: OSC</h3>
          <Toggle
            label="Enable Experimental OSC"
            checked={oscEnabled}
            onChange={setOscEnabled}
            description="Disabled by default. Keep off unless you explicitly need Live OSC controls."
          />
          <div className="grid grid-cols-1 md:grid-cols-3 gap-2 mt-3">
            <Input label="Host" value={oscHost} onChange={(e) => setOscHost(e.target.value)} placeholder="127.0.0.1" />
            <Input label="Port" value={oscPort} onChange={(e) => setOscPort(e.target.value)} placeholder="9000" />
            <Input label="Tempo (BPM)" value={oscTempo} onChange={(e) => setOscTempo(e.target.value)} placeholder="128" />
          </div>
          <div className="flex flex-wrap gap-2 mt-3">
            <Button size="sm" variant="secondary" disabled={!oscEnabled || oscBusy} onClick={() => runOsc('play')}>Play</Button>
            <Button size="sm" variant="secondary" disabled={!oscEnabled || oscBusy} onClick={() => runOsc('stop')}>Stop</Button>
            <Button size="sm" variant="secondary" disabled={!oscEnabled || oscBusy} onClick={() => runOsc('tempo')}>Set Tempo</Button>
            <Button size="sm" variant="secondary" disabled={!oscEnabled || oscBusy} onClick={() => runOsc('click-on')}>Click On</Button>
            <Button size="sm" variant="secondary" disabled={!oscEnabled || oscBusy} onClick={() => runOsc('click-off')}>Click Off</Button>
          </div>
          {oscMessage && <p className="mt-2 text-xs text-text-secondary">{oscMessage}</p>}
        </div>

          {/* Refresh Library */}
        <div className="border-t border-border-default pt-6">
          <h3 className="text-sm font-medium text-text-secondary mb-2">Refresh Library</h3>
          <p className="text-xs text-text-muted mb-3">
            Update metadata (sets, bounces, timestamps) for all existing projects. Does not add new projects.
          </p>
          <div className="flex items-center gap-3">
            <Button
              variant="secondary"
              onClick={() => refreshLibrary.mutate()}
              disabled={refreshLibrary.isPending}
            >
              {refreshLibrary.isPending ? 'Refreshing...' : 'Refresh Now'}
            </Button>
            {refreshLibrary.data && (
              <span className="text-sm text-text-secondary">
                Checked {refreshLibrary.data.found} projects ({refreshLibrary.data.updated} updated
                {refreshLibrary.data.missing > 0 && `, ${refreshLibrary.data.missing} missing`}
                {refreshLibrary.data.errors.length > 0 && `, ${refreshLibrary.data.errors.length} errors`})
              </span>
            )}
          </div>
          {refreshLibrary.isError && (
            <p className="mt-2 text-sm text-red-400">{String(refreshLibrary.error)}</p>
          )}
        </div>

        {/* Ableton Tweaks (options.txt) */}
        <div className="border-t border-border-default pt-6">
          <div className="flex items-center justify-between mb-2">
            <h3 className="text-sm font-medium text-text-secondary">Ableton Tweaks (options.txt)</h3>
            <span className="px-2 py-0.5 rounded bg-brand-500/20 text-brand-400 text-[10px] uppercase font-bold">Pro</span>
          </div>
          <p className="text-xs text-text-muted mb-4">
            Toggle hidden Ableton Live features. Changes take effect after restarting Ableton.
          </p>
          <AbletonTweaksSection />
        </div>

        {/* Import Projects */}
        <div className="border-t border-border-default pt-6">
          <h3 className="text-sm font-medium text-text-secondary mb-2">Import Projects</h3>
          <p className="text-xs text-text-muted mb-3">
            Discover Ableton project folders in your root folder that aren't in the library yet.
          </p>
          <div className="flex items-center gap-3">
            <Button
              variant="secondary"
              onClick={handleDiscover}
              disabled={discoverProjects.isPending || !rootFolder}
            >
              {discoverProjects.isPending ? 'Discovering...' : 'Discover Untracked'}
            </Button>
            {discoverProjects.isError && (
              <span className="text-sm text-red-400">{String(discoverProjects.error)}</span>
            )}
          </div>

          {/* Discovered projects checklist */}
          {discoveredList.length > 0 && (
            <div className="mt-4">
              <div className="flex items-center justify-between mb-2">
                <span className="text-sm text-text-secondary">
                  {discoveredList.length} untracked project{discoveredList.length !== 1 ? 's' : ''} found
                </span>
                <div className="flex gap-3 text-xs">
                  <button
                    className="text-brand-400 hover:text-brand-300"
                    onClick={() => setSelectedPaths(new Set(discoveredList.map((p) => p.path)))}
                  >
                    Select All
                  </button>
                  <button
                    className="text-brand-400 hover:text-brand-300"
                    onClick={() => setSelectedPaths(new Set())}
                  >
                    Select None
                  </button>
                </div>
              </div>
              <div className="max-h-64 overflow-y-auto rounded-lg border border-border-default bg-bg-elevated/50">
                {discoveredList.map((project) => (
                  <label
                    key={project.path}
                    className="flex items-center gap-3 px-3 py-2 hover:bg-bg-surface/50 cursor-pointer border-b border-border-default/50 last:border-b-0"
                  >
                    <input
                      type="checkbox"
                      checked={selectedPaths.has(project.path)}
                      onChange={() => togglePath(project.path)}
                      className="rounded border-border-default bg-bg-surface text-brand-500 focus:ring-brand-500"
                    />
                    <div className="flex-1 min-w-0">
                      <span className="text-sm text-text-primary truncate block">{project.name}</span>
                      {project.genre_label && (
                        <span className="text-xs text-text-muted">{project.genre_label}</span>
                      )}
                    </div>
                  </label>
                ))}
              </div>
              <div className="mt-3 flex items-center gap-3">
                <Button
                  onClick={handleImport}
                  disabled={selectedCount === 0 || importProjects.isPending}
                >
                  {importProjects.isPending
                    ? 'Importing...'
                    : `Import ${selectedCount} Selected`}
                </Button>
                {importProjects.data && (
                  <span className="text-sm text-green-400">
                    Imported {importProjects.data.new} new project{importProjects.data.new !== 1 ? 's' : ''}
                    {importProjects.data.errors.length > 0 &&
                      ` (${importProjects.data.errors.length} errors)`}
                  </span>
                )}
              </div>
            </div>
          )}

          {/* Show message when discover returned empty */}
          {discoverProjects.isSuccess && discoveredList.length === 0 && (
            <p className="mt-3 text-sm text-text-muted">
              No untracked projects found. All projects in your root folder are already in the library.
            </p>
          )}
        </div>
      </div>
    </div>
  );
}

function SoundCloudSection({ scPublicUpload, setScPublicUpload }: { scPublicUpload: boolean; setScPublicUpload: (v: boolean) => void }) {
  const scAuth = useSoundCloudAuthStatus();
  const scLogout = useSoundCloudLogout();

  return (
    <div className="space-y-3">
      <Toggle
        label="Upload as Public"
        checked={scPublicUpload}
        onChange={setScPublicUpload}
        description="When enabled, bounces uploaded to SoundCloud will be public. Default is private."
      />
      {scAuth.data?.logged_in && (
        <div className="flex items-center gap-3">
          <span className="text-sm text-text-secondary">
            Logged in as <span className="text-orange-400 font-medium">{scAuth.data.username}</span>
          </span>
          <Button
            variant="secondary"
            size="sm"
            onClick={() => scLogout.mutate()}
            disabled={scLogout.isPending}
          >
            {scLogout.isPending ? 'Logging out...' : 'Logout'}
          </Button>
        </div>
      )}
      {scAuth.data && !scAuth.data.logged_in && (
        <p className="text-xs text-text-muted">Not logged in. Click the SoundCloud button on a bounce to connect.</p>
      )}
    </div>
  );
}

function AbletonTweaksSection() {
  const { data: options, refetch } = useQuery({
    queryKey: ['ableton_options'],
    queryFn: () => tauriInvoke<Array<{ key: string; description: string; enabled: boolean }>>('get_ableton_options'),
  });

  const toggleOption = async (key: string, enabled: boolean) => {
    await tauriInvoke('set_ableton_option', { key, enabled });
    refetch();
  };

  if (!options) return <div className="text-xs text-text-muted">Loading tweaks...</div>;

  return (
    <div className="space-y-3">
      {options.map((opt) => (
        <Toggle
          key={opt.key}
          label={opt.key.replace('-', '')}
          checked={opt.enabled}
          onChange={(val) => toggleOption(opt.key, val)}
          description={opt.description}
        />
      ))}
    </div>
  );
}
