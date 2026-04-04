import { useLibraryStore } from '../../stores/libraryStore';
import { SORT_OPTIONS } from '../../lib/constants';
import { Button } from '../ui/Button';
import { ColumnSelector } from './ColumnSelector';
import { MOD_KEY_LABEL } from '../../lib/platform';
import { useLink } from '../../hooks/useLink';
import { useTranslation } from '../../lib/i18n';

interface TopBarProps {
  isAdding: boolean;
  onAddProject: () => void;
  onRandomProject: () => void;
  projectCount: number;
}

export function TopBar({ isAdding, onAddProject, onRandomProject, projectCount }: TopBarProps) {
  const { t } = useTranslation();
  const searchQuery = useLibraryStore((s) => s.searchQuery);
  const setSearchQuery = useLibraryStore((s) => s.setSearchQuery);
  const sortBy = useLibraryStore((s) => s.sortBy);
  const setSortBy = useLibraryStore((s) => s.setSortBy);
  const viewMode = useLibraryStore((s) => s.viewMode);
  const setViewMode = useLibraryStore((s) => s.setViewMode);
  const selectedIds = useLibraryStore((s) => s.selectedProjectIds);
  const clearSelection = useLibraryStore((s) => s.clearSelection);
  const { data: link } = useLink();

  return (
    <div className="flex items-center gap-3">
      {/* Ableton Link Status */}
      <div 
        className={`flex items-center gap-2 px-2.5 py-1.5 rounded-lg border transition-all ${
          link?.active 
            ? 'bg-brand-500/10 border-brand-500/30 text-brand-400' 
            : 'bg-bg-elevated border-border-default text-text-muted opacity-50'
        }`}
        title={link?.active ? `Link Active: ${link.peers} peer(s)` : 'Ableton Link Offline'}
      >
        <div className={`h-2 w-2 rounded-full ${link?.active ? 'bg-brand-500 animate-pulse' : 'bg-text-muted'}`} />
        <span className="text-xs font-bold leading-none tracking-tight">LINK</span>
        {link?.active && (
          <span className="text-[10px] font-mono border-l border-brand-500/30 pl-2 ml-1">
            {Math.round(link.bpm)} BPM
          </span>
        )}
      </div>

      {/* Search */}
      <div className="relative flex-1 max-w-md">
        <input
          id="search-input"
          data-testid="search-input"
          type="text"
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
          placeholder={t.library.searchPlaceholder}
          className="w-full rounded-lg border border-border-default bg-bg-elevated pl-9 pr-3 py-2 text-sm text-text-primary placeholder-text-muted focus:border-brand-500 focus:outline-none focus:ring-1 focus:ring-brand-500"
        />
        <svg className="absolute left-3 top-1/2 -translate-y-1/2 h-4 w-4 text-text-muted" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
        </svg>
      </div>

      {/* Sort — only in grid view (table uses column headers) */}
      {viewMode === 'grid' && (
        <select
          value={sortBy}
          onChange={(e) => setSortBy(e.target.value)}
          className="rounded-lg border border-border-default bg-bg-elevated px-3 py-2 text-sm text-text-primary focus:border-brand-500 focus:outline-none"
        >
          {SORT_OPTIONS.map((opt) => (
            <option key={opt.value} value={opt.value}>{opt.label}</option>
          ))}
        </select>
      )}

      {/* Column selector — only in table view */}
      {viewMode === 'table' && <ColumnSelector />}

      {/* View toggle */}
      <div className="flex rounded-lg border border-border-default overflow-hidden">
        <button
          data-testid="view-grid"
          onClick={() => setViewMode('grid')}
          className={`px-2.5 py-2 transition-colors ${
            viewMode === 'grid'
              ? 'bg-bg-surface text-text-primary'
              : 'bg-bg-elevated text-text-secondary hover:text-text-primary'
          }`}
          title="Grid view"
        >
          <svg className="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2V6zm10 0a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2V6zM4 16a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2H6a2 2 0 01-2-2v-2zm10 0a2 2 0 012-2h2a2 2 0 012 2v2a2 2 0 01-2 2h-2a2 2 0 01-2-2v-2z" />
          </svg>
        </button>
        <button
          data-testid="view-table"
          onClick={() => setViewMode('table')}
          className={`px-2.5 py-2 transition-colors border-l border-border-default ${
            viewMode === 'table'
              ? 'bg-bg-surface text-text-primary'
              : 'bg-bg-elevated text-text-secondary hover:text-text-primary'
          }`}
          title="Table view"
        >
          <svg className="h-4 w-4" fill="none" stroke="currentColor" viewBox="0 0 24 24">
            <path strokeLinecap="round" strokeLinejoin="round" strokeWidth={2} d="M4 6h16M4 10h16M4 14h16M4 18h16" />
          </svg>
        </button>
      </div>

      {/* Random Project */}
      <Button
        variant="secondary"
        size="sm"
        onClick={onRandomProject}
        disabled={projectCount === 0}
        data-testid="random-project-button"
        title={`Random project (${MOD_KEY_LABEL}+Shift+R)`}
      >
        <svg className="h-4 w-4" viewBox="0 0 24 24" fill="none" stroke="currentColor">
          <rect x="3" y="3" width="18" height="18" rx="3" strokeWidth={2} />
          <circle cx="8.5" cy="8.5" r="1.5" fill="currentColor" stroke="none" />
          <circle cx="12" cy="12" r="1.5" fill="currentColor" stroke="none" />
          <circle cx="15.5" cy="15.5" r="1.5" fill="currentColor" stroke="none" />
        </svg>
      </Button>

      {/* Batch selection indicator */}
      {selectedIds.length > 0 && (
        <div className="flex items-center gap-2 ml-2 text-xs text-text-secondary">
          <span data-testid="selection-count" className="rounded-full bg-bg-elevated px-2 py-1">
            {selectedIds.length} selected
          </span>
          <button
            data-testid="clear-selection"
            type="button"
            onClick={clearSelection}
            className="text-[11px] text-text-muted hover:text-text-primary"
          >
            Clear
          </button>
        </div>
      )}

      {/* Add Project */}
      <Button
        size="sm"
        onClick={onAddProject}
        disabled={isAdding}
      >
        {isAdding ? (
          <span className="inline-flex items-center gap-1.5">
            <svg className="h-3.5 w-3.5 animate-spin" fill="none" viewBox="0 0 24 24">
              <circle className="opacity-25" cx="12" cy="12" r="10" stroke="currentColor" strokeWidth="4" />
              <path className="opacity-75" fill="currentColor" d="M4 12a8 8 0 018-8V0C5.373 0 0 5.373 0 12h4z" />
            </svg>
            Adding...
          </span>
        ) : (
          '+ Add Project'
        )}
      </Button>
    </div>
  );
}
