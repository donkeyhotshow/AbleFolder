import { useState } from 'react';
import { useNavigate } from 'react-router-dom';
import { useCollections, useCreateCollection, useDeleteCollection } from '../hooks/useCollections';
import { TopBar } from '../components/library/TopBar';
import { EmptyState } from '../components/ui/EmptyState';
import { Button } from '../components/ui/Button';
import { logger } from '../lib/logger';

export function CollectionsView() {
  const { data: collections, isLoading } = useCollections();
  const createCollection = useCreateCollection();
  const deleteCollection = useDeleteCollection();
  const navigate = useNavigate();

  const [isCreating, setIsCreating] = useState(false);
  const [newName, setNewName] = useState('');
  const [newDesc, setNewDesc] = useState('');

  const handleCreate = async (e: React.FormEvent) => {
    e.preventDefault();
    if (!newName.trim()) return;
    try {
      await createCollection.mutateAsync({ name: newName, description: newDesc });
      setIsCreating(false);
      setNewName('');
      setNewDesc('');
    } catch (err) {
      logger.error('Failed to create collection', err);
    }
  };

  const handleDelete = async (e: React.MouseEvent, id: number) => {
    e.stopPropagation();
    if (confirm('Are you sure you want to delete this collection? Projects will not be deleted.')) {
      deleteCollection.mutate(id);
    }
  };

  return (
    <div data-testid="collections-view" className="space-y-4">
      <TopBar
        isAdding={false}
        onAddProject={() => {}}
        onRandomProject={() => {}}
        projectCount={collections?.length ?? 0}
      />
      <div className="flex items-center justify-between">
        <h2 className="text-xl font-bold font-brand pb-2">Virtual Collections</h2>
        <Button onClick={() => setIsCreating(true)} variant="primary" data-testid="create-collection" className="text-sm">
          + New Collection
        </Button>
      </div>

      {isCreating && (
        <form onSubmit={handleCreate} className="bg-bg-elevated p-4 rounded-lg border border-border-default space-y-3">
          <h3 className="text-sm font-medium">Create Collection</h3>
          <input
            autoFocus
            data-testid="collection-name"
            type="text"
            placeholder="Name"
            value={newName}
            onChange={(e) => setNewName(e.target.value)}
            className="w-full bg-bg-surface border border-border-default rounded px-3 py-1.5 text-sm"
          />
          <input
            data-testid="collection-description"
            type="text"
            placeholder="Description (optional)"
            value={newDesc}
            onChange={(e) => setNewDesc(e.target.value)}
            className="w-full bg-bg-surface border border-border-default rounded px-3 py-1.5 text-sm"
          />
          <div className="flex justify-end gap-2 pt-2">
            <Button type="button" variant="secondary" onClick={() => setIsCreating(false)}>Cancel</Button>
            <Button data-testid="save-collection" type="submit" variant="primary" disabled={createCollection.isPending || !newName.trim()}>
              Create
            </Button>
          </div>
        </form>
      )}

      {isLoading ? (
        <div className="text-sm text-text-secondary">Loading collections...</div>
      ) : !collections?.length && !isCreating ? (
        <EmptyState
          title="No Collections"
          description="Create virtual collections to group your projects without moving files."
          action={<Button onClick={() => setIsCreating(true)}>Create Collection</Button>}
        />
      ) : (
        <div data-testid="collections-list" className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-4">
          {collections?.map(col => (
            <div
              key={col.id}
              data-testid={`collection-${col.id}`}
              onClick={() => navigate(`/collections/${col.id}`)}
              className="bg-bg-elevated border border-border-default rounded-lg p-4 hover:border-brand-500 cursor-pointer transition-colors group relative"
            >
              <h3 className="font-bold text-lg">{col.name}</h3>
              <p className="text-sm text-text-secondary mt-1 line-clamp-2">
                {col.description || 'No description'}
              </p>
              <button
                onClick={(e) => handleDelete(e, col.id)}
                className="absolute top-3 right-3 opacity-0 group-hover:opacity-100 p-1.5 text-red-500 hover:bg-red-500/10 rounded transition-all"
                title="Delete collection"
              >
                <svg className="w-4 h-4" viewBox="0 0 24 24" fill="none" stroke="currentColor">
                  <path strokeLinecap="round" strokeLinejoin="round" strokeWidth="2" d="M19 7l-.867 12.142A2 2 0 0116.138 21H7.862a2 2 0 01-1.995-1.858L5 7m5 4v6m4-6v6m1-10V4a1 1 0 00-1-1h-4a1 1 0 00-1 1v3M4 7h16" />
                </svg>
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
