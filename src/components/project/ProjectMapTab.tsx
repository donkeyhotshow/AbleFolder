import { useQuery } from '@tanstack/react-query';
import { tauriInvoke } from '../../hooks/useTauriInvoke';
import type { ProjectMap, ProjectMapNode } from '../../types';
import { useState } from 'react';

interface ProjectMapTabProps {
  projectId: number;
}

export function ProjectMapTab({ projectId }: ProjectMapTabProps) {
  const { data: projectMap, isLoading, error } = useQuery({
    queryKey: ['project_map', projectId],
    queryFn: () => tauriInvoke<ProjectMap>('get_project_map', { id: projectId }),
  });

  if (isLoading) {
    return (
      <div className="flex animate-pulse flex-col items-center justify-center p-12 text-text-muted text-sm space-y-4">
        <div className="w-8 h-8 border-4 border-brand-500 border-t-transparent rounded-full animate-spin"></div>
        <p>Parsing .als file...</p>
      </div>
    );
  }

  if (error) {
    return (
      <div className="p-8 text-center text-red-400 bg-red-400/10 rounded-lg">
        <p className="font-semibold mb-2">Could not build Project Map</p>
        <p className="text-xs text-text-muted">{String(error)}</p>
      </div>
    );
  }

  if (!projectMap || projectMap.tracks.length === 0) {
    return (
      <div className="p-8 text-center text-text-muted">
        <p>No tracks found in the map.</p>
      </div>
    );
  }

  const trackCount = countTracks(projectMap.tracks);

  return (
    <div className="space-y-4 font-mono text-sm">
      <div className="flex items-center justify-between text-xs text-text-muted mb-2">
        <span>Project Architecture ({trackCount} tracks total)</span>
      </div>

      <div className="bg-bg-elevated rounded-lg p-4 overflow-x-auto">
        <div className="min-w-fit flex flex-col gap-1">
          {projectMap.tracks.map((track) => (
            <MapNode key={track.id} node={track} level={0} />
          ))}
        </div>
      </div>
    </div>
  );
}

function countTracks(tracks: ProjectMapNode[]): number {
  let count = 0;
  for (const track of tracks) {
    count += 1 + countTracks(track.children);
  }
  return count;
}

interface MapNodeProps {
  node: ProjectMapNode;
  level: number;
}

function MapNode({ node, level }: MapNodeProps) {
  const [expanded, setExpanded] = useState(true);
  const hasChildren = node.children && node.children.length > 0;
  const isGroup = node.track_type.toLowerCase() === 'group';

  // Determine colors based on type
  let typeColor = 'text-gray-400';
  let bgColor = 'bg-bg-surface';
  let label = node.track_type.substring(0, 3).toUpperCase();
  
  switch (node.track_type.toLowerCase()) {
    case 'audio': typeColor = 'text-blue-400'; label = 'AUD'; break;
    case 'midi': typeColor = 'text-amber-400'; label = 'MID'; break;
    case 'group': typeColor = 'text-white font-bold'; bgColor = 'bg-brand-600/20'; label = 'GRP'; break;
    case 'return': typeColor = 'text-purple-400'; label = 'RTN'; break;
    case 'master': typeColor = 'text-red-400 font-bold'; label = 'MST'; bgColor = 'border border-red-500/30'; break;
  }

  return (
    <div className="flex flex-col">
      <div 
        className={`flex items-start rounded px-2 py-1.5 hover:bg-bg-highlight group transition-colors ${bgColor}`}
        style={{ marginLeft: `${level * 16}px` }}
      >
        {/* Toggle icon for groups */}
        <div className="w-5 flex-shrink-0 flex items-center justify-center mt-0.5">
          {hasChildren && isGroup ? (
            <button
              onClick={() => setExpanded(!expanded)}
              className="text-text-muted hover:text-text-primary"
            >
              <svg className={`w-3 h-3 transition-transform ${expanded ? 'rotate-90' : ''}`} fill="none" viewBox="0 0 24 24" stroke="currentColor">
                <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M9 5l7 7-7 7" />
              </svg>
            </button>
          ) : (
            <span className="w-3 h-3 inline-block"></span>
          )}
        </div>

        {/* Track Info */}
        <div className="flex flex-1 items-center flex-wrap gap-2 truncate">
          <span className={`text-[10px] px-1.5 py-0.5 rounded bg-black/30 font-bold shrink-0 ${typeColor}`}>
            {label}
          </span>
          <span className="text-text-primary truncate font-medium">
            {node.name}
          </span>
          
          {/* Plugins */}
          {node.plugins && node.plugins.length > 0 && (
            <div className="flex items-center flex-wrap gap-1 ml-auto shrink-0 flex-1 justify-end opacity-60 group-hover:opacity-100 transition-opacity pl-4 min-w-[50px]">
              {node.plugins.map((plugin, idx) => (
                <span key={idx} className="bg-bg-component rounded px-1.5 py-0.5 text-[10px] text-text-secondary whitespace-nowrap border border-white/5 truncate max-w-[150px]" title={plugin}>
                  {plugin}
                </span>
              ))}
            </div>
          )}
        </div>
      </div>

      {/* Children tree */}
      {hasChildren && expanded && (
        <div className="flex flex-col gap-1 mt-1 border-l border-border-default/50" style={{ marginLeft: `${(level * 16) + 10}px` }}>
          {node.children.map((child) => (
            <MapNode key={child.id} node={child} level={0} /> // We reset level here because margin is handled by the container padding instead, wait no, let's keep level incrementing or container padding.
          ))}
        </div>
      )}
    </div>
  );
}
