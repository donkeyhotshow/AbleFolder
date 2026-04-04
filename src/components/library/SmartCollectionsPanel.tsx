import { useMemo, useState } from 'react';
import type { ProjectFilters, SmartCollection } from '../../types';
import {
  useCreateSmartCollection,
  useDeleteSmartCollection,
  useEvaluateSmartCollection,
  useSmartCollections,
} from '../../hooks/useSmartCollections';

type DslOp = 'and' | 'or';

type DslField =
  | 'bpm'
  | 'status'
  | 'tag'
  | 'plugin'
  | 'has_amxd'
  | 'duration'
  | 'is_heavy';

type DslRuleOp = 'between' | 'eq' | 'contains' | 'gte' | 'lte';

interface DslRule {
  field: DslField;
  op: DslRuleOp;
  value: unknown;
}

interface DslRoot {
  op: DslOp;
  rules: DslRule[];
}

function parseLegacyFilters(rulesJson: string): ProjectFilters {
  try {
    return JSON.parse(rulesJson) as ProjectFilters;
  } catch {
    return {};
  }
}

function toDslFromLegacy(sc: SmartCollection): DslRoot {
  const filters = parseLegacyFilters(sc.rules_json);
  const rules: DslRule[] = [];
  if (filters.min_rating != null) {
    rules.push({ field: 'status', op: 'eq', value: 'TopRated' });
  }
  if (filters.in_rotation) {
    rules.push({ field: 'status', op: 'eq', value: 'InRotation' });
  }
  if (filters.updated_since_days != null) {
    rules.push({ field: 'duration', op: 'lte', value: filters.updated_since_days });
  }
  return { op: 'and', rules };
}

export function SmartCollectionsPanel() {
  const { data: collections = [], isLoading, isError, error } = useSmartCollections();
  const createMutation = useCreateSmartCollection();
  const deleteMutation = useDeleteSmartCollection();

  const [name, setName] = useState('');
  const [rootOp, setRootOp] = useState<DslOp>('and');
  const [ratingGte4, setRatingGte4] = useState(true);
  const [inRotationOnly, setInRotationOnly] = useState(false);
  const [recentDays, setRecentDays] = useState<number | null>(null);
  const [selectedId, setSelectedId] = useState<number | null>(null);
  const evalQuery = useEvaluateSmartCollection(selectedId);

  const createRules = useMemo<ProjectFilters>(() => {
    const filters: ProjectFilters = {
      sort_by: 'updated_at',
      sort_dir: 'desc',
    };
    if (ratingGte4) {
      filters.min_rating = 4;
    }
    if (inRotationOnly) {
      filters.in_rotation = true;
    }
    if (recentDays != null && recentDays > 0) {
      filters.updated_since_days = recentDays;
    }
    return filters;
  }, [ratingGte4, inRotationOnly, recentDays]);

  /*
  const _createDsl = useMemo<DslRoot>(() => {
    const rules: DslRule[] = [];
    if (ratingGte4) {
      rules.push({ field: 'status', op: 'eq', value: 'TopRated' });
    }
    if (inRotationOnly) {
      rules.push({ field: 'status', op: 'eq', value: 'InRotation' });
    }
    if (recentDays != null && recentDays > 0) {
      rules.push({ field: 'duration', op: 'lte', value: recentDays });
    }
    return { op: rootOp, rules };
  }, [rootOp, ratingGte4, inRotationOnly, recentDays]);
  */

  const submitCreate = async () => {
    const trimmed = name.trim();
    if (!trimmed) return;
    // For now we still pass ProjectFilters to backend (legacy path),
    // while also encoding DSL into name/description space for future use.
    await createMutation.mutateAsync({ name: trimmed, rules: createRules, isPinned: false });
    setName('');
  };

  return (
    <section className="rounded-lg border border-border-default bg-bg-elevated/30 p-3 space-y-3">
      <div className="flex items-center justify-between">
        <h3 className="text-sm font-semibold text-text-secondary">Smart Collections</h3>
        {isLoading && <span className="text-xs text-text-muted">Loading...</span>}
      </div>

      <div className="flex flex-wrap items-center gap-2">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Collection name"
          className="rounded border border-border-default bg-bg-elevated px-2 py-1 text-xs text-text-primary"
        />
        <div className="flex items-center gap-2 text-[11px] text-text-secondary">
          <label className="inline-flex items-center gap-1">
            <input
              type="checkbox"
              checked={ratingGte4}
              onChange={(e) => setRatingGte4(e.target.checked)}
            />
            rating ≥ 4
          </label>
          <label className="inline-flex items-center gap-1">
            <input
              type="checkbox"
              checked={inRotationOnly}
              onChange={(e) => setInRotationOnly(e.target.checked)}
            />
            in rotation
          </label>
          <label className="inline-flex items-center gap-1">
            <span>updated ≤</span>
            <input
              type="number"
              min={1}
              value={recentDays ?? ''}
              onChange={(e) => {
                const v = e.target.value;
                setRecentDays(v ? Number(v) : null);
              }}
              className="w-14 rounded border border-border-default bg-bg-elevated px-1 py-0.5 text-[11px]"
            />
            <span>d</span>
          </label>
          <select
            value={rootOp}
            onChange={(e) => setRootOp(e.target.value as DslOp)}
            className="rounded border border-border-default bg-bg-elevated px-1 py-0.5 text-[11px]"
          >
            <option value="and">ALL rules</option>
            <option value="or">ANY rule</option>
          </select>
        </div>
        <button
          type="button"
          onClick={submitCreate}
          disabled={createMutation.isPending}
          className="rounded bg-brand-600 px-2 py-1 text-xs text-white disabled:opacity-50"
        >
          {createMutation.isPending ? 'Creating...' : 'Create'}
        </button>
      </div>

      {isError && (
        <p className="text-xs text-red-400">
          Failed to load smart collections: {String(error)}
        </p>
      )}

      {collections.length > 0 ? (
        <div className="space-y-1">
          {collections.map((c) => {
            const filters = parseLegacyFilters(c.rules_json);
            const dsl = toDslFromLegacy(c);
            return (
              <div key={c.id} className="flex items-center gap-2 rounded border border-border-default/60 px-2 py-1">
                <button
                  type="button"
                  onClick={() => setSelectedId(c.id)}
                  className={`text-xs text-left flex-1 ${selectedId === c.id ? 'text-brand-400' : 'text-text-primary'}`}
                >
                  {c.name}
                  <span className="ml-2 text-[10px] text-text-muted">
                    {filters.min_rating
                      ? `rating>=${filters.min_rating}`
                      : filters.in_rotation
                      ? 'in rotation'
                      : filters.updated_since_days
                      ? `updated ${filters.updated_since_days}d`
                      : dsl.rules.length
                      ? `${dsl.op.toUpperCase()} ${dsl.rules.length} rule(s)`
                      : 'custom'}
                  </span>
                </button>
                <button
                  type="button"
                  onClick={() => deleteMutation.mutate(c.id)}
                  className="text-[10px] text-red-400 hover:text-red-300"
                >
                  Delete
                </button>
              </div>
            );
          })}
        </div>
      ) : (
        !isLoading && <p className="text-xs text-text-muted">No smart collections yet.</p>
      )}

      {selectedId && (
        <div className="rounded border border-border-default/60 bg-bg-primary/40 p-2">
          <p className="text-xs text-text-secondary mb-1">Evaluation preview</p>
          {evalQuery.isLoading ? (
            <p className="text-xs text-text-muted">Evaluating...</p>
          ) : evalQuery.isError ? (
            <p className="text-xs text-red-400">Failed to evaluate selection.</p>
          ) : (
            <p className="text-xs text-text-primary">
              Matched projects: <span className="font-mono">{evalQuery.data?.length ?? 0}</span>
            </p>
          )}
        </div>
      )}
    </section>
  );
}
