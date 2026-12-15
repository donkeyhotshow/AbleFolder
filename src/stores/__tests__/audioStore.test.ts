import { beforeEach, describe, expect, it, vi } from 'vitest';
import { useAudioStore } from '../audioStore';
import type { Bounce, Project } from '../../types';

vi.mock('../spotifyPlayerStore', () => ({
  useSpotifyPlayerStore: {
    getState: () => ({ player: null }),
  },
}));

const mockBounce: Bounce = {
  id: 1,
  project_id: 1,
  bounce_path: '/path/to/bounce.wav',
  modified_time: '2024-01-01T00:00:00Z',
  duration_seconds: 180.5,
};

const mockProject: Project = {
  id: 1,
  name: 'Test Project',
  project_path: '/path/to/project',
  genre_label: 'Electronic',
  musical_key: 'C',
  camelot_key: null,
  status: 'Arrange',
  rating: null,
  bpm: 120,
  in_rotation: false,
  notes: '',
  artwork_path: null,
  current_set_path: null,
  archived: false,
  missing: false,
  is_duplicate: false,
  progress: null,
  health_score: 100,
  health_level: 'excellent',
  last_worked_on: null,
  created_at: '2024-01-01T00:00:00Z',
  updated_at: '2024-01-01T00:00:00Z',
  tags: [],
  cover_type: 'none',
  cover_locked: false,
  cover_seed: null,
  cover_style_preset: 'default',
  cover_asset_id: null,
  cover_updated_at: null,
  has_missing_deps: false,
  als_parsed_at: null,
  live_version: null,
  pinned_bounce_id: null,
};

describe('audioStore', () => {
  beforeEach(() => {
    useAudioStore.setState({
      currentBounce: null,
      currentProject: null,
      isPlaying: false,
      progress: 0,
      duration: 0,
      volume: 1,
      loop: false,
    });
  });

  it('initializes with the default state', () => {
    const state = useAudioStore.getState();

    expect(state.currentBounce).toBeNull();
    expect(state.currentProject).toBeNull();
    expect(state.isPlaying).toBe(false);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
    expect(state.volume).toBe(1);
    expect(state.loop).toBe(false);
    expect(state.audioElement).toBeInstanceOf(HTMLAudioElement);
  });

  it('sets the current track', () => {
    useAudioStore.getState().setCurrentTrack(mockBounce, mockProject);

    const state = useAudioStore.getState();
    expect(state.currentBounce).toEqual(mockBounce);
    expect(state.currentProject).toEqual(mockProject);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
  });

  it('sets the playing state', () => {
    useAudioStore.getState().setIsPlaying(true);
    expect(useAudioStore.getState().isPlaying).toBe(true);

    useAudioStore.getState().setIsPlaying(false);
    expect(useAudioStore.getState().isPlaying).toBe(false);
  });

  it('sets the volume', () => {
    const audioElement = useAudioStore.getState().audioElement;

    useAudioStore.getState().setVolume(0.5);

    expect(useAudioStore.getState().volume).toBe(0.5);
    expect(audioElement.volume).toBe(0.5);
  });

  it('sets loop mode', () => {
    const audioElement = useAudioStore.getState().audioElement;

    useAudioStore.getState().setLoop(true);

    expect(useAudioStore.getState().loop).toBe(true);
    expect(audioElement.loop).toBe(true);
  });

  it('clears the current track', () => {
    useAudioStore.getState().setCurrentTrack(mockBounce, mockProject);
    useAudioStore.getState().clearTrack();

    const state = useAudioStore.getState();
    expect(state.currentBounce).toBeNull();
    expect(state.currentProject).toBeNull();
    expect(state.isPlaying).toBe(false);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
  });
});
