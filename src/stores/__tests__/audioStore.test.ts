import { describe, it, expect, beforeEach, vi } from 'vitest';
import { useAudioStore } from '../audioStore';
import type { Bounce, Project } from '../../types';

// Mock Spotify player store
vi.mock('../spotifyPlayerStore', () => ({
  useSpotifyPlayerStore: {
    getState: () => ({ player: null }),
  },
}));

describe('audioStore', () => {
  beforeEach(() => {
    // Reset store state
    useAudioStore.setState({
      currentBounce: null,
      currentProject: null,
      isPlaying: false,
      progress: 0,
      duration: 0,
      volume: 1.0,
      loop: false,
    });
  });

  it('should initialize with default state', () => {
    const state = useAudioStore.getState();
    
    expect(state.currentBounce).toBeNull();
    expect(state.currentProject).toBeNull();
    expect(state.isPlaying).toBe(false);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
    expect(state.volume).toBe(1.0);
    expect(state.loop).toBe(false);
    expect(state.audioElement).toBeInstanceOf(HTMLAudioElement);
  });

  it('should set current track', () => {
    const mockBounce: Bounce = {
      id: 1,
      project_id: 1,
      bounce_path: '/path/to/bounce.wav',
      modified_time: '2024-01-01T00:00:00Z',
      duration_seconds: 180.5,
      mp3_url: null,
    };

    const mockProject: Project = {
      id: 1,
      name: 'Test Project',
      project_path: '/path/to/project',
      genre_label: 'Electronic',
      status: 'In Progress',
      rating: null,
      bpm: 120,
      musical_key: 'C',
      in_rotation: 0,
      is_favorite: 0,
      notes: '',
      artwork_path: null,
      current_set_path: null,
      archived: 0,
      missing: 0,
      is_duplicate: 0,
      progress: null,
      health_score: 100,
      health_level: 'excellent',
      audio_track_count: 0,
      midi_track_count: 0,
      group_track_count: 0,
      return_track_count: 0,
      arrangement_length_beats: 0,
      arrangement_length_bars: 0,
      has_tempo_automation: 0,
      time_signature_numerator: null,
      time_signature_denominator: null,
      is_backup: 0,
      last_worked_on: null,
      created_at: '2024-01-01T00:00:00Z',
      updated_at: '2024-01-01T00:00:00Z',
      cover_type: 'none',
      cover_locked: 0,
      cover_seed: null,
      cover_style_preset: 'default',
      cover_asset_id: null,
      cover_updated_at: null,
      cover_url: null,
      has_missing_deps: 0,
      als_parsed_at: null,
      live_version: null,
      sha256: null,
      bpm_auto: null,
      key_auto: null,
      bpm_key_confidence: null,
      bpm_key_analyzed_at: null,
      clip_count: 0,
      scene_count: 0,
      is_frozen: 0,
    };

    useAudioStore.getState().setCurrentTrack(mockBounce, mockProject);
    
    const state = useAudioStore.getState();
    expect(state.currentBounce).toEqual(mockBounce);
    expect(state.currentProject).toEqual(mockProject);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
  });

  it('should set playing state', () => {
    useAudioStore.getState().setIsPlaying(true);
    expect(useAudioStore.getState().isPlaying).toBe(true);

    useAudioStore.getState().setIsPlaying(false);
    expect(useAudioStore.getState().isPlaying).toBe(false);
  });

  it('should set volume', () => {
    const mockAudioElement = useAudioStore.getState().audioElement;
    
    useAudioStore.getState().setVolume(0.5);
    
    expect(useAudioStore.getState().volume).toBe(0.5);
    expect(mockAudioElement.volume).toBe(0.5);
  });

  it('should set loop', () => {
    const mockAudioElement = useAudioStore.getState().audioElement;
    
    useAudioStore.getState().setLoop(true);
    
    expect(useAudioStore.getState().loop).toBe(true);
    expect(mockAudioElement.loop).toBe(true);
  });

  it('should clear track', () => {
    const mockBounce: Bounce = {
      id: 1,
      project_id: 1,
      bounce_path: '/path/to/bounce.wav',
      modified_time: '2024-01-01T00:00:00Z',
      duration_seconds: 180.5,
      mp3_url: null,
    };

    const mockProject: Project = {
      id: 1,
      name: 'Test Project',
      project_path: '/path/to/project',
      genre_label: 'Electronic',
      status: 'In Progress',
      rating: null,
      bpm: 120,
      musical_key: 'C',
      in_rotation: 0,
      is_favorite: 0,
      notes: '',
      artwork_path: null,
      current_set_path: null,
      archived: 0,
      missing: 0,
      is_duplicate: 0,
      progress: null,
      health_score: 100,
      health_level: 'excellent',
      audio_track_count: 0,
      midi_track_count: 0,
      group_track_count: 0,
      return_track_count: 0,
      arrangement_length_beats: 0,
      arrangement_length_bars: 0,
      has_tempo_automation: 0,
      time_signature_numerator: null,
      time_signature_denominator: null,
      is_backup: 0,
      last_worked_on: null,
      created_at: '2024-01-01T00:00:00Z',
      updated_at: '2024-01-01T00:00:00Z',
      cover_type: 'none',
      cover_locked: 0,
      cover_seed: null,
      cover_style_preset: 'default',
      cover_asset_id: null,
      cover_updated_at: null,
      cover_url: null,
      has_missing_deps: 0,
      als_parsed_at: null,
      live_version: null,
      sha256: null,
      bpm_auto: null,
      key_auto: null,
      bpm_key_confidence: null,
      bmp_key_analyzed_at: null,
      clip_count: 0,
      scene_count: 0,
      is_frozen: 0,
    };

    // Set track first
    useAudioStore.getState().setCurrentTrack(mockBounce, mockProject);
    
    // Then clear it
    useAudioStore.getState().clearTrack();
    
    const state = useAudioStore.getState();
    expect(state.currentBounce).toBeNull();
    expect(state.currentProject).toBeNull();
    expect(state.isPlaying).toBe(false);
    expect(state.progress).toBe(0);
    expect(state.duration).toBe(0);
  });
});