import type { EmailThread } from '@/src/shared/types';
import { useMemo } from 'react';
import type { TTSQueueState } from '../types';
import { useTTSPlayer } from './useTTSPlayer';
import { useTTSTracks, type TTSTracksDeps } from './useTTSTracks';

/**
 * Orchestrates TTS playback of unread email summaries.
 * Composes `useTTSTracks` (summary fetching) + `useTTSPlayer` (audio playback).
 *
 * Accepts injected dependencies for cross-feature DIP compliance.
 */
export function useEmailTTSQueue(
  unreadThreads: EmailThread[],
  deps: TTSTracksDeps,
) {
  const { tracks, summarizing } = useTTSTracks(unreadThreads, deps);
  const { queue, state: reading } = useTTSPlayer(tracks, summarizing);

  const state: TTSQueueState = useMemo(
    () => ({ ...reading, tracks, summarizing }),
    [reading, tracks, summarizing],
  );
  const { play, pause, resume, stop, next, prev } = queue;

  return { state, play, pause, resume, stop, next, prev };
}
