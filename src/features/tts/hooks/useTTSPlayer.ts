import { useEffect, useState, useSyncExternalStore } from 'react';
import {
  onPauseChange,
  pauseAudio,
  resumeAudio,
} from '../services/audioOutput';
import { ReadingQueue } from '../services/readingQueue';
import { endSpeech, prepareSpeech, speak } from '../services/speak';
import type { TTSTrack } from '../types';

/** Reads the tracks aloud one after another, and stops when it is unmounted. */
export function useTTSPlayer(tracks: TTSTrack[], isMoreComing: boolean) {
  const [queue] = useState(
    () =>
      new ReadingQueue({
        speak,
        prepare: prepareSpeech,
        pause: pauseAudio,
        resume: resumeAudio,
        end: endSpeech,
      }),
  );
  const state = useSyncExternalStore(queue.subscribe, queue.getState);

  useEffect(() => {
    queue.setTracks(tracks, isMoreComing);
  }, [queue, tracks, isMoreComing]);

  useEffect(() => {
    const unsubscribe = onPauseChange((isPaused) => queue.setPaused(isPaused));
    return () => {
      unsubscribe();
      if (queue.getState().track) queue.stop();
    };
  }, [queue]);

  return { queue, state };
}
