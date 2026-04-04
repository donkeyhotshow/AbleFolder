import { useState, useMemo } from 'react';
import { useParams, useNavigate } from 'react-router-dom';
import { useCollections, useCollectionProjects, useUpdateCollection } from '../hooks/useCollections';
import { ProjectTable } from '../components/library/ProjectTable';
import { EmptyState } from '../components/ui/EmptyState';
import { Button } from '../components/ui/Button';

export function CollectionDetailView() {
  const { id } = useParams<{ id: string }>();
  const collectionId = parseInt(id || '0');
  const navigate = useNavigate();

  const { data: collections } = useCollections();
  const { data: projects, isLoading } = useCollectionProjects(collectionId);
  const updateCollection = useUpdateCollection();

  const collection = useMemo(() => collections?.find(c => c.id === collectionId), [collections, collectionId]);

  const [isEditing, setIsEditing] = useState(false);
  const [editName, setEditName] = useState('');
  const [editDesc, setEditDesc] = useState('');

  const handleEditOpen = () => {
    if (collection) {
      setEditName(collection.name);
      setEditDesc(collection.description);
      setIsEditing(true);
    }
  };

  const handleSave = async () => {
    if (!editName.trim()) return;
    await updateCollection.mutateAsync({ id: collectionId, name: editName, description: editDesc });
    setIsEditing(false);
  };

  if (!collection && !isLoading) {
    return (
      <EmptyState
        title="Collection not found"
        description="This collection might have been deleted."
        action={<Button onClick={() => navigate('/collections')}>Back to Collections</Button>}
      />
    );
  }

  return (
    <div className="space-y-4">
      {/* Header */}
      <div className="flex items-start justify-between">
        <div className="flex items-center gap-3">
          <button
            onClick={() => navigate('/collections')}
            className="text-text-secondary hover:text-text-primary transition-colors p-1"
            title="Back to Collections"
          >
            &larr;
          </button>
          
          {isEditing ? (
            <div className="space-y-2">
              <input
                autoFocus
                value={editName}
                onChange={(e) => setEditName(e.target.value)}
                className="text-2xl font-bold bg-bg-surface border border-border-default rounded px-3 py-1 text-text-primary"
              />
              <input
                value={editDesc}
                onChange={(e) => setEditDesc(e.target.value)}
                placeholder="Description"
                className="w-full text-sm bg-bg-surface border border-border-default rounded px-3 py-1 text-text-primary"
              />
              <div className="flex gap-2">
                <Button size="sm" variant="secondary" onClick={() => setIsEditing(false)}>Cancel</Button>
                <Button size="sm" variant="primary" onClick={handleSave}>Save</Button>
              </div>
            </div>
          ) : (
            <div>
              <h1 className="text-2xl font-bold text-text-primary">{collection?.name}</h1>
              <p className="text-sm text-text-secondary mt-1">{collection?.description || 'No description'}</p>
            </div>
          )}
        </div>

        {!isEditing && (
          <Button variant="secondary" onClick={handleEditOpen}>
            Edit Details
          </Button>
        )}
      </div>

      {/* Projects */}
      {isLoading ? (
        <div className="text-sm text-text-secondary">Loading projects...</div>
      ) : !projects?.length ? (
        <EmptyState
          title="Collection is empty"
          description="You can add projects to collections by right-clicking them in your Library."
          action={<Button onClick={() => navigate('/')}>Go to Library</Button>}
        />
      ) : (
        <ProjectTable projects={projects} />
      )}
    </div>
  );
}
