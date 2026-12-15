import { useQuery, useMutation, useQueryClient } from '@tanstack/react-query';
import { getLocalRows, insertLocalRow, updateLocalRow } from '../lib/localDatabase';
import type { Project, ProjectFilters, ProjectStatus } from '../types';

export function useProjects(filters: ProjectFilters) {
  return useQuery({
    queryKey: ['projects', filters],
    queryFn: async () => {
      const [projects, relations, tags] = await Promise.all([
        getLocalRows('projects'),
        getLocalRows('project_tags'),
        getLocalRows('tags'),
      ]);
      let results = projects.map((project) => ({
        ...project,
        tags: relations
          .filter((relation) => relation.project_id === project.id)
          .map((relation) => tags.find((tag) => tag.id === relation.tag_id))
          .filter((tag) => tag !== undefined),
      }));

      if (!filters.show_archived) results = results.filter((project) => !project.archived);
      if (filters.statuses?.length) results = results.filter((project) => filters.statuses!.includes(project.status));
      if (filters.in_rotation) results = results.filter((project) => project.in_rotation);
      if (filters.min_rating) results = results.filter((project) => (project.rating ?? 0) >= filters.min_rating!);
      if (filters.updated_since_days) {
        const cutoff = Date.now() - filters.updated_since_days * 24 * 60 * 60 * 1000;
        results = results.filter((project) => project.last_worked_on && Date.parse(project.last_worked_on) >= cutoff);
      }
      if (filters.tag_ids?.length) {
        results = results.filter((project) =>
          relations.some((relation) => relation.project_id === project.id && filters.tag_ids!.includes(relation.tag_id))
        );
      }
      if (filters.search_query) {
        const term = filters.search_query.toLocaleLowerCase();
        results = results.filter((project) =>
          [project.name, project.notes, project.genre_label, project.musical_key]
            .some((value) => value?.toLocaleLowerCase().includes(term))
        );
      }

      const sortBy = filters.sort_by || 'last_worked_on';
      const direction = filters.sort_dir === 'asc' ? 1 : -1;
      results.sort((left, right) => {
        const a = left[sortBy as keyof Project];
        const b = right[sortBy as keyof Project];
        if (a == null && b == null) return 0;
        if (a == null) return 1;
        if (b == null) return -1;
        return (a < b ? -1 : a > b ? 1 : 0) * direction;
      });
      return results;
    },
  });
}

export function useProjectDetail(id: number) {
  return useQuery({
    queryKey: ['project', id],
    queryFn: async () => {
      const [projects, relations, tags] = await Promise.all([
        getLocalRows('projects'),
        getLocalRows('project_tags'),
        getLocalRows('tags'),
      ]);
      const project = projects.find((item) => item.id === id);
      if (!project) throw new Error('Project not found on this device');
      return {
        ...project,
        tags: relations
          .filter((relation) => relation.project_id === id)
          .map((relation) => tags.find((tag) => tag.id === relation.tag_id))
          .filter((tag) => tag !== undefined),
      };
    },
    enabled: id > 0,
  });
}

export function useCreateProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (name: string) => {
      const now = new Date().toISOString();
      return insertLocalRow('projects', {
        user_id: 'local-device',
        name: name.trim(),
        project_path: '',
        genre_label: '',
        musical_key: '',
        status: 'Sketch',
        rating: null,
        bpm: null,
        in_rotation: false,
        notes: '',
        artwork_path: null,
        current_set_path: null,
        archived: false,
        missing: false,
        progress: 0,
        last_worked_on: now,
        created_at: now,
        updated_at: now,
        cover_type: 'none',
        cover_locked: false,
        cover_seed: null,
        cover_style_preset: '',
        cover_asset_id: null,
        cover_updated_at: null,
        cover_url: null,
      });
    },
    onSuccess: () => {
      queryClient.invalidateQueries({ queryKey: ['projects'] });
    },
  });
}

export function useUpdateProject() {
  const queryClient = useQueryClient();
  return useMutation({
    mutationFn: async (args: {
      id: number;
      name?: string;
      status?: ProjectStatus;
      rating?: number | null;
      bpm?: number | null;
      in_rotation?: boolean;
      notes?: string;
      genre_label?: string;
      musical_key?: string;
      archived?: boolean;
      progress?: number | null;
    }) => {
      const { id, ...updates } = args;
      return updateLocalRow('projects', id, { ...updates, updated_at: new Date().toISOString() });
    },
    onSuccess: (_, variables) => {
      queryClient.invalidateQueries({ queryKey: ['projects'] });
      queryClient.invalidateQueries({ queryKey: ['project', variables.id] });
    },
  });
}
