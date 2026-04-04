import { useNavigate } from 'react-router-dom';
import { useSimilarProjects } from '../../hooks/useProjects';
import { ProjectCard } from '../library/ProjectCard';
import { LoadingSkeleton } from '../ui/LoadingSkeleton';

interface SimilarProjectsTabProps {
  projectId: number;
}

export function SimilarProjectsTab({ projectId }: SimilarProjectsTabProps) {
  const { data: similar, isLoading } = useSimilarProjects(projectId);
  const navigate = useNavigate();

  if (isLoading) return <LoadingSkeleton />;

  if (!similar || similar.length === 0) {
    return (
      <div className="flex flex-col items-center justify-center py-12 text-center border-2 border-dashed border-border-default rounded-lg">
        <p className="text-text-secondary text-sm">No similar projects found yet.</p>
        <p className="text-text-muted text-xs mt-1">
          Add more projects or ensure yours have plugins/BPM/keys extracted.
        </p>
      </div>
    );
  }

  return (
    <div className="space-y-6">
      <div className="flex items-center justify-between">
        <h3 className="text-lg font-bold font-brand">Recommended Matches</h3>
        <span className="text-xs text-text-muted">
          Based on plugins, BPM and musical key similarity
        </span>
      </div>

      <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-4 gap-4">
        {similar.map(({ project, score, reasons }, index) => (
          <div key={project.id} className="relative group">
            <ProjectCard
              project={project}
              index={index}
              isFocused={false}
              onClick={() => navigate(`/project/${project.id}`)}
            />
            <div className="absolute top-2 right-2 px-2 py-0.5 bg-brand-500 text-white text-[10px] font-bold rounded-full shadow-lg opacity-90">
              {Math.round(score * 100)}% Match
            </div>
            {reasons && reasons.length > 0 && (
              <div className="absolute inset-x-0 bottom-0 translate-y-full mt-1 text-[10px] text-text-secondary line-clamp-2">
                {reasons.slice(0, 2).join(' • ')}
              </div>
            )}
          </div>
        ))}
      </div>
    </div>
  );
}
