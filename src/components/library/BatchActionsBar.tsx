import { useEffect, useState } from 'react';
import { open } from '@tauri-apps/plugin-dialog';
import { Button } from '../ui/Button';
import { PROJECT_STATUSES } from '../../lib/constants';
import { useLibraryStore } from '../../stores/libraryStore';
import { tauriInvoke } from '../../hooks/useTauriInvoke';
import type { Tag, Collection } from '../../types';

export function BatchActionsBar() {
  const selectedIds = useLibraryStore((s) => s.selectedProjectIds);
  const clearSelection = useLibraryStore((s) => s.clearSelection);
  const [isApplying, setIsApplying] = useState(false);
  const [allTags, setAllTags] = useState<Tag[]>([]);
  const [collections, setCollections] = useState<Collection[]>([]);
  const [isLoadingMeta, setIsLoadingMeta] = useState(false);

  useEffect(() => {
    if (!selectedIds.length) return;
    let cancelled = false;

    const loadMeta = async () => {
      setIsLoadingMeta(true);
      try {
        const [tags, cols] = await Promise.all([
          tauriInvoke<Tag[]>('get_all_tags', {}),
          tauriInvoke<Collection[]>('get_collections', {}),
        ]);
        if (!cancelled) {
          setAllTags(tags);
          setCollections(cols);
        }
      } finally {
        if (!cancelled) setIsLoadingMeta(false);
      }
    };

    loadMeta();

    return () => {
      cancelled = true;
    };
  }, [selectedIds.length]);

  if (selectedIds.length === 0) return null;

  const applyStatus = async (status: string) => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      await tauriInvoke('bulk_update_projects', {
        ids: selectedIds,
        status,
      });
    } finally {
      setIsApplying(false);
    }
  };

  const applyRating = async (rating: number | null) => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      await tauriInvoke('bulk_update_projects', {
        ids: selectedIds,
        rating,
      });
    } finally {
      setIsApplying(false);
    }
  };

  const archiveSelected = async () => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      await tauriInvoke('bulk_update_projects', {
        ids: selectedIds,
        archived: true,
      });
    } finally {
      setIsApplying(false);
    }
  };

  const archiveAsZip = async () => {
    if (!selectedIds.length) return;
    const target = await open({ directory: true, multiple: false, title: 'Select Archive Folder' });
    if (!target) return;
    setIsApplying(true);
    try {
      await tauriInvoke('archive_projects', {
        projectIds: selectedIds,
        targetDir: target as string,
      });
    } finally {
      setIsApplying(false);
    }
  };

  const addTagToAll = async (tagId: number) => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      for (const id of selectedIds) {
        await tauriInvoke<void>('add_tag_to_project', { projectId: id, tagId });
      }
    } finally {
      setIsApplying(false);
    }
  };

  const removeTagFromAll = async (tagId: number) => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      for (const id of selectedIds) {
        await tauriInvoke<void>('remove_tag_from_project', { projectId: id, tagId });
      }
    } finally {
      setIsApplying(false);
    }
  };

  const addToCollectionForAll = async (collectionId: number) => {
    if (!selectedIds.length) return;
    setIsApplying(true);
    try {
      for (const id of selectedIds) {
        await tauriInvoke<void>('add_project_to_collection', { collectionId, projectId: id });
      }
    } finally {
      setIsApplying(false);
    }
  };

  return (
    <div data-testid="batch-actions" className="flex flex-wrap items-center gap-3 rounded-lg border border-border-default bg-bg-elevated/40 px-3 py-2">
      <span data-testid="selection-count" className="text-xs text-text-secondary">
        {selectedIds.length} selected
      </span>

      {/* Status */}
      <div className="flex items-center gap-1">
        <span className="text-[11px] text-text-muted">Status:</span>
        <select
          className="rounded border border-border-default bg-bg-elevated px-2 py-1 text-xs text-text-primary"
          defaultValue=""
          onChange={(e) => {
            const v = e.target.value;
            if (v) applyStatus(v);
            e.target.value = '';
          }}
          disabled={isApplying}
        >
          <option value="">Set…</option>
          {PROJECT_STATUSES.map((s) => (
            <option key={s} value={s}>{s}</option>
          ))}
        </select>
      </div>

      {/* Rating */}
      <div className="flex items-center gap-1">
        <span className="text-[11px] text-text-muted">Rating:</span>
        <select
          className="rounded border border-border-default bg-bg-elevated px-2 py-1 text-xs text-text-primary"
          defaultValue=""
          onChange={(e) => {
            const v = e.target.value;
            if (v === 'clear') {
              applyRating(null);
            } else if (v) {
              applyRating(Number(v));
            }
            e.target.value = '';
          }}
          disabled={isApplying}
        >
          <option value="">Set…</option>
          {[1, 2, 3, 4, 5].map((r) => (
            <option key={r} value={r}>{r}★</option>
          ))}
          <option value="clear">Clear</option>
        </select>
      </div>

      {/* Collections */}
      <div className="flex items-center gap-1">
        <span className="text-[11px] text-text-muted">Collection:</span>
        <select
          className="rounded border border-border-default bg-bg-elevated px-2 py-1 text-xs text-text-primary"
          defaultValue=""
          onChange={(e) => {
            const v = e.target.value;
            if (v) {
              addToCollectionForAll(Number(v));
            }
            e.target.value = '';
          }}
          disabled={isApplying || isLoadingMeta || collections.length === 0}
        >
          <option value="">
            {isLoadingMeta ? 'Loading…' : collections.length === 0 ? 'No collections' : 'Add to…'}
          </option>
          {collections.map((c) => (
            <option key={c.id} value={c.id}>
              {c.name}
            </option>
          ))}
        </select>
      </div>

      {/* Tags */}
      <div className="flex items-center gap-1">
        <span className="text-[11px] text-text-muted">Tags:</span>
        <select
          className="rounded border border-border-default bg-bg-elevated px-2 py-1 text-xs text-text-primary"
          defaultValue=""
          onChange={(e) => {
            const v = e.target.value;
            if (!v) return;
            const [action, idStr] = v.split(':');
            const tagId = Number(idStr);
            if (!tagId) return;
            if (action === 'add') {
              addTagToAll(tagId);
            } else if (action === 'remove') {
              removeTagFromAll(tagId);
            }
            e.target.value = '';
          }}
          disabled={isApplying || isLoadingMeta || allTags.length === 0}
        >
          <option value="">
            {isLoadingMeta ? 'Loading…' : allTags.length === 0 ? 'No tags' : 'Choose…'}
          </option>
          {allTags.map((t) => (
            <option key={t.id} value={`add:${t.id}`}>
              + {t.name}
            </option>
          ))}
          {allTags.length > 0 && (
            <optgroup label="Remove from all">
              {allTags.map((t) => (
                <option key={`rm-${t.id}`} value={`remove:${t.id}`}>
                  − {t.name}
                </option>
              ))}
            </optgroup>
          )}
        </select>
      </div>

      <Button
        size="sm"
        variant="secondary"
        disabled={isApplying}
        onClick={archiveSelected}
      >
        Mark Archived
      </Button>

      <Button
        size="sm"
        variant="secondary"
        disabled={isApplying}
        onClick={archiveAsZip}
      >
        Archive as ZIP
      </Button>

      <button
        data-testid="clear-selection"
        type="button"
        onClick={clearSelection}
        className="ml-auto text-[11px] text-text-muted hover:text-text-primary"
      >
        Clear selection
      </button>
    </div>
  );
}

