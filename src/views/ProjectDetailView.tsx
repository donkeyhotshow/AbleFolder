import { useState, useEffect, useRef } from 'react';
import { useParams, useNavigate, useLocation } from 'react-router-dom';
import { useProjectDetail, useUpdateProject } from '../hooks/useProjects';
import { ProjectHeader } from '../components/project/ProjectHeader';
import { TagInput } from '../components/project/TagInput';
import { CurrentSetSection } from '../components/project/CurrentSetSection';
import { SnapshotsCard } from '../components/project/SnapshotsCard';
import { SnapshotsHistoryTab } from '../components/project/SnapshotsHistoryTab';
import { OutdatedBouncesCard } from '../components/project/OutdatedBouncesCard';
import { SmartFixerCard } from '../components/project/SmartFixerCard';
import { TimelineTab } from '../components/timeline/TimelineTab';
import { TasksTab } from '../components/tasks/TasksTab';
import { ReferencesTab } from '../components/references/ReferencesTab';
import { AssetsTab } from '../components/assets/AssetsTab';
import { InsightsTab } from '../components/insights/InsightsTab';
import { PluginsTab } from '../components/project/PluginsTab';
import { SimilarProjectsTab } from '../components/project/SimilarProjectsTab';
import { ProjectMapTab } from '../components/project/ProjectMapTab';
import { TimeMachineTab } from '../components/project/TimeMachineTab';

import { NotesPanel } from '../components/project/NotesPanel';
import { Button } from '../components/ui/Button';
import { useAudioPlayer } from '../hooks/useAudioPlayer';
import { useAudioStore } from '../stores/audioStore';
import { open } from '@tauri-apps/plugin-dialog';
import { tauriInvoke } from '../hooks/useTauriInvoke';
import { logger } from '../lib/logger';

const TABS = [
  { key: 'timeline', label: 'Timeline' },
  { key: 'history', label: 'History' },
  { key: 'versions', label: 'Time Machine' },
  { key: 'notes', label: 'Notes' },
  { key: 'tasks', label: 'Tasks' },
  { key: 'references', label: 'References' },
  { key: 'assets', label: 'Assets' },
  { key: 'map', label: 'Map' },
  { key: 'plugins', label: 'Plugins' },
  { key: 'similar', label: 'Similar' },
  { key: 'insights', label: 'Insights' },
] as const;

type TabKey = (typeof TABS)[number]['key'];

export function ProjectDetailView() {
  const { id } = useParams<{ id: string }>();
  const navigate = useNavigate();
  const location = useLocation();
  const projectId = parseInt(id || '0');
  const { data: detail, isLoading, error } = useProjectDetail(projectId);
  const updateProject = useUpdateProject();
  const [activeTab, setActiveTab] = useState<TabKey>('timeline');
  const { play } = useAudioPlayer();
  const autoPreviewDone = useRef(false);
  const [isArchiving, setIsArchiving] = useState(false);
  const [archiveMessage, setArchiveMessage] = useState<string | null>(null);
  const [archiveError, setArchiveError] = useState<string | null>(null);

  // Auto-preview: play latest bounce for 30s when arriving via Random
  useEffect(() => {
    if (
      !autoPreviewDone.current &&
      (location.state as { autoPreview?: boolean })?.autoPreview &&
      detail?.bounces?.length
    ) {
      autoPreviewDone.current = true;
      const bounce = detail.bounces[0];
      play(bounce, detail.project);

      const timer = setTimeout(() => {
        const state = useAudioStore.getState();
        if (state.currentBounce?.id === bounce.id) {
          state.audioElement.pause();
        }
      }, 30000);

      return () => clearTimeout(timer);
    }
  }, [detail, location.state, play]);

  if (isLoading) {
    return <div className="text-text-secondary">Loading project...</div>;
  }

  if (error || !detail) {
    return (
      <div className="text-center py-16">
        <p className="text-text-secondary mb-4">Project not found</p>
        <Button variant="secondary" onClick={() => navigate('/')}>Back to Library</Button>
      </div>
    );
  }

  const { project, sets, bounces, sessions } = detail;

  const totalSessionSeconds = sessions.reduce(
    (acc, s) => acc + (s.duration_seconds ?? 0),
    0,
  );
  const totalSessionHours = totalSessionSeconds / 3600;
  const sessionCount = sessions.length;
  const recentSessions = sessions.slice(0, 5);

  const handleArchiveZip = async () => {
    setArchiveMessage(null);
    setArchiveError(null);
    const target = await open({
      directory: true,
      multiple: false,
      title: 'Select Archive Folder',
    });
    if (!target) return;

    setIsArchiving(true);
    try {
      const zipPath = await tauriInvoke<string>('archive_project', {
        projectId: project.id,
        targetDir: target as string,
      });
      const short = zipPath.split(/[/\\]/).pop() || zipPath;
      setArchiveMessage(`Archived as ${short}`);
      setTimeout(() => setArchiveMessage(null), 4000);
    } catch (err) {
      logger.error('Archive failed:', err);
      const msg = err instanceof Error ? err.message : 'Archive failed';
      setArchiveError(msg);
      setTimeout(() => setArchiveError(null), 5000);
    } finally {
      setIsArchiving(false);
    }
  };

  return (
    <div className="space-y-4">
      {/* Back button */}
      <button
        data-testid="back-to-library"
        onClick={() => navigate('/')}
        className="text-sm text-text-secondary hover:text-text-primary transition-colors"
      >
        &larr; Back to Library
      </button>

      {/* Header area: ProjectHeader + CurrentSetSection + quick actions */}
      <div className="flex gap-6 items-start">
        <div className="flex-1 min-w-0">
          <ProjectHeader
            project={project}
            onUpdate={(field, value) => {
              updateProject.mutate({ id: project.id, [field]: value });
            }}
          />
        </div>
        <div className="w-72 shrink-0 space-y-3">
          <CurrentSetSection project={project} sets={sets} />
          <SmartFixerCard projectId={project.id} />
          <OutdatedBouncesCard projectId={project.id} />
          <SnapshotsCard projectId={project.id} />
          <div className="p-3 rounded-md border border-border-subtle bg-surface-subtle space-y-1 text-xs">
            <div className="flex items-baseline justify-between">
              <span className="font-medium text-text-primary">Time in project</span>
              <span className="text-text-secondary">
                {sessionCount} session{sessionCount === 1 ? '' : 's'}
              </span>
            </div>
            <div className="text-sm text-brand-300 font-semibold">
              {totalSessionHours > 0 ? totalSessionHours.toFixed(totalSessionHours >= 10 ? 0 : 1) : '0'} h
            </div>
            {recentSessions.length > 0 && (
              <div className="pt-1 border-t border-border-subtle space-y-0.5">
                {recentSessions.map((s) => (
                  <div key={s.id} className="flex justify-between gap-2">
                    <span className="truncate text-text-secondary">
                      {s.source === 'auto' ? 'Auto' : 'Manual'}
                    </span>
                    <span className="text-text-muted">
                      {s.duration_seconds != null
                        ? `${Math.round(s.duration_seconds / 60)} min`
                        : 'in progress'}
                    </span>
                  </div>
                ))}
              </div>
            )}
          </div>
          <div className="space-y-1">
            <Button
              size="sm"
              variant="secondary"
              disabled={isArchiving}
              onClick={handleArchiveZip}
              className="w-full"
            >
              {isArchiving ? 'Archiving…' : 'Archive as ZIP'}
            </Button>
            {archiveMessage && (
              <p className="text-[11px] text-green-400 truncate" title={archiveMessage}>
                {archiveMessage}
              </p>
            )}
            {archiveError && (
              <p className="text-[11px] text-red-400 truncate" title={archiveError}>
                {archiveError}
              </p>
            )}
          </div>

          <div className="border-t border-border-subtle pt-3">
             <LanshareButton />
          </div>
        </div>
      </div>

      {/* Tags (always visible, not inside a tab) */}
      <TagInput projectId={project.id} tags={project.tags} />

      {/* Tab bar */}
      <div className="border-b border-border-default">
        <nav className="flex gap-1">
          {TABS.map((tab) => (
            <button
              key={tab.key}
              onClick={() => setActiveTab(tab.key)}
              className={`px-4 py-2 text-sm font-medium transition-colors border-b-2 ${
                activeTab === tab.key
                  ? 'border-brand-500 text-brand-400'
                  : 'border-transparent text-text-secondary hover:text-text-primary'
              }`}
            >
              {tab.label}
            </button>
          ))}
        </nav>
      </div>

      {/* Tab content */}
      <div className="min-h-[400px]">
        {activeTab === 'timeline' && (
          <TimelineTab project={project} bounces={bounces} />
        )}
        {activeTab === 'history' && (
          <SnapshotsHistoryTab projectId={project.id} />
        )}
        {activeTab === 'notes' && (
          <NotesPanel projectId={project.id} />
        )}
        {activeTab === 'versions' && (
          <TimeMachineTab projectId={project.id} />
        )}
        {activeTab === 'tasks' && (
          <TasksTab projectId={project.id} />
        )}
        {activeTab === 'references' && (
          <ReferencesTab projectId={project.id} />
        )}
        {activeTab === 'assets' && (
          <AssetsTab projectId={project.id} />
        )}
        {activeTab === 'map' && (
          <ProjectMapTab projectId={project.id} />
        )}
        {activeTab === 'plugins' && (

          <PluginsTab projectId={project.id} />
        )}
        {activeTab === 'similar' && (
          <SimilarProjectsTab projectId={project.id} />
        )}
        {activeTab === 'insights' && (
          <InsightsTab
            project={project}
            bounces={bounces}
            sessions={sessions}
          />
        )}
      </div>
    </div>
  );
}

function LanshareButton() {
  const [lanIp, setLanIp] = useState<string | null>(null);
  const [token, setToken] = useState<string | null>(null);
  const [showQr, setShowQr] = useState(false);

  const getIp = async () => {
    try {
      const ip = await tauriInvoke<string>('get_lan_ip');
      const status = await tauriInvoke<{ token: string, port: number }>('get_lanshare_status');
      setLanIp(ip);
      setToken(status.token);
      setShowQr(true);
    } catch (err) {
      logger.error('Failed to get LAN info:', err);
    }
  };

  const url = lanIp && token ? `http://${lanIp}:5006/?token=${token}` : '';
  const qrUrl = url ? `https://api.qrserver.com/v1/create-qr-code/?size=150x150&data=${encodeURIComponent(url)}` : '';

  return (
    <div className="space-y-2">
      <Button
        size="sm"
        variant="secondary"
        onClick={getIp}
        className="w-full"
      >
        📱 Share to Mobile
      </Button>
      {showQr && lanIp && token && (
        <div className="p-3 bg-white rounded-lg flex flex-col items-center gap-2 animate-in fade-in zoom-in duration-200">
           <img src={qrUrl} alt="QR Code" className="w-32 h-32" />
           <p className="text-[10px] text-gray-800 font-mono text-center break-all">{url}</p>
           <button 
             onClick={() => setShowQr(false)}
             className="text-[10px] text-gray-500 hover:text-gray-900 underline"
           >
             Close
           </button>
        </div>
      )}
    </div>
  );
}
