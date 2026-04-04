import { useCallback, useRef } from 'react';
import { useAudioStore } from '../stores/audioStore';
import type { Bounce, Project } from '../types';

// Check if we're running in Tauri environment
const isTauri = typeof window !== 'undefined' && (window as any).__TAURI__;

// Lazy import convertFileSrc
let convertFileSrcFunction: any = null;

const getConvertFileSrc = async () => {
  if (!isTauri) return null;
  if (!convertFileSrcFunction) {
    try {
      const { convertFileSrc } = await import('@tauri-apps/api/core');
      convertFileSrcFunction = convertFileSrc;
    } catch (error) {
      console.warn('Failed to load Tauri convertFileSrc:', error);
      return null;
    }
  }
  return convertFileSrcFunction;
};

export function useAudioPlayer() {
  const {
    currentBounce,
    currentProject,
    isPlaying,
    progress,
    duration,
    setCurrentTrack,
    setIsPlaying,
    setProgress,
    audioElement,
  } = useAudioStore();

  // Track play request to prevent race conditions
  const playRequestId = useRef(0);

  const play = useCallback(async (bounce: Bounce, project: Project) => {
    const audio = audioElement;
    if (!audio) return;

    // Increment play request ID for this specific play call
    const thisRequestId = ++playRequestId.current;

    if (currentBounce?.id === bounce.id) {
      if (isPlaying) {
        audio.pause();
        setIsPlaying(false);
      } else {
        audio.play().then(() => {
          // Only update state if this is still the latest request
          if (playRequestId.current === thisRequestId) {
            setIsPlaying(true);
          }
        }).catch(err => {
          console.error('Playback failed:', err);
        });
      }
      return;
    }

    let src = bounce.bounce_path;
    
    // Convert file path for Tauri if available
    if (isTauri) {
      const convertFileSrc = await getConvertFileSrc();
      if (convertFileSrc) {
        src = convertFileSrc(bounce.bounce_path);
      }
    }

    audio.src = src;
    audio.play().then(() => {
      // Only update state if this is still the latest request
      if (playRequestId.current === thisRequestId) {
        setIsPlaying(true);
        setCurrentTrack(bounce, project);
      }
    }).catch(err => {
      console.error('Playback failed:', err);
    });
    // Update track immediately (but state won't show playing until play resolves)
    setCurrentTrack(bounce, project);
  }, [audioElement, currentBounce, isPlaying, setCurrentTrack, setIsPlaying]);

  const togglePlayPause = useCallback(() => {
    const audio = audioElement;
    if (!audio || !currentBounce) return;

    if (isPlaying) {
      audio.pause();
      setIsPlaying(false);
    } else {
      audio.play();
      setIsPlaying(true);
    }
  }, [audioElement, currentBounce, isPlaying, setIsPlaying]);

  const seek = useCallback((time: number) => {
    const audio = audioElement;
    if (!audio) return;
    audio.currentTime = time;
    setProgress(time);
  }, [audioElement, setProgress]);

  const stop = useCallback(() => {
    const audio = audioElement;
    if (!audio) return;
    audio.pause();
    audio.currentTime = 0;
    setIsPlaying(false);
    setProgress(0);
  }, [audioElement, setIsPlaying, setProgress]);

  return {
    currentBounce,
    currentProject,
    isPlaying,
    progress,
    duration,
    play,
    togglePlayPause,
    seek,
    stop,
  };
}
