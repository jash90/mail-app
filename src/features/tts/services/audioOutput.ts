import {
  createAudioPlayer,
  setAudioModeAsync,
  type AudioPlayer,
  type AudioStatus,
} from 'expo-audio';
import { TTSError } from '@/src/shared/services/errors';
import { abortable, throwIfAborted } from './abort';

/** Shown on the lock screen, where it must not say whose mail is read. */
const LOCK_SCREEN_TITLE = 'Mail summaries';

const START_TIMEOUT_MS = 10_000;

/** Near the end of a file a player also reports that it stands still. */
const END_SECONDS = 0.3;

type PauseListener = (isPaused: boolean) => void;

let player: AudioPlayer | null = null;
let isPaused = false;
const pauseListeners = new Set<PauseListener>();

function setPaused(value: boolean): void {
  if (isPaused === value) return;
  isPaused = value;
  pauseListeners.forEach((listener) => listener(value));
}

async function getPlayer(): Promise<AudioPlayer> {
  if (player) return player;
  await setAudioModeAsync({
    // The user asked to hear it, so the silent switch does not matter
    playsInSilentMode: true,
    // Music of other apps stops for the time of reading and may go on after it
    interruptionMode: 'doNotMix',
    shouldPlayInBackground: true,
  });
  if (!player) {
    // Without this, that music would start again between two sentences
    player = createAudioPlayer(null, {
      updateInterval: 250,
      keepAudioSessionActive: true,
    });
    player.setActiveForLockScreen(true, { title: LOCK_SCREEN_TITLE });
  }
  return player;
}

const isStoppedMidway = (status: AudioStatus): boolean =>
  status.isLoaded &&
  !status.isBuffering &&
  status.duration - status.currentTime > END_SECONDS;

/** Settles when the file was played to its end or cannot be played. */
function waitForEnd(output: AudioPlayer, onSound?: () => void) {
  let stopWaiting = () => {};
  const end = new Promise<void>((resolve, reject) => {
    const fail = (cause: unknown) =>
      reject(
        new TTSError(
          'PLAYBACK_FAILED',
          'The sound could not be played.',
          cause,
        ),
      );
    let hasStarted = false;
    const timer = setInterval(() => {
      if (!hasStarted && !isPaused) fail('The player did not start');
    }, START_TIMEOUT_MS);

    const subscription = output.addListener(
      'playbackStatusUpdate',
      (status: AudioStatus) => {
        if (status.didJustFinish) {
          resolve();
        } else if (status.error) {
          fail(status.error);
        } else if (status.playing) {
          if (!hasStarted) onSound?.();
          hasStarted = true;
          setPaused(false);
        } else if (hasStarted && isStoppedMidway(status)) {
          // A phone call, another app or the lock screen paused it
          setPaused(true);
        }
      },
    );
    stopWaiting = () => {
      clearInterval(timer);
      subscription.remove();
    };
  });
  return { end, stopWaiting };
}

/** Plays the file to its end. A pause only makes that later. */
export async function playAudio(
  path: string,
  { signal, onSound }: { signal: AbortSignal; onSound?: () => void },
): Promise<void> {
  const output = await getPlayer();
  throwIfAborted(signal);
  const { end, stopWaiting } = waitForEnd(output, onSound);
  try {
    output.replace({ uri: `file://${path}` });
    if (!isPaused) output.play();
    await abortable(end, signal);
  } catch (error) {
    output.pause();
    throw error;
  } finally {
    stopWaiting();
  }
}

export function pauseAudio(): void {
  setPaused(true);
  player?.pause();
}

export function resumeAudio(): void {
  setPaused(false);
  player?.play();
}

/** What is read next starts to play, even if the last thing was paused. */
export const clearPause = (): void => setPaused(false);

export function onPauseChange(listener: PauseListener): () => void {
  pauseListeners.add(listener);
  return () => {
    pauseListeners.delete(listener);
  };
}

/** Lets other apps play again and takes the controls off the lock screen. */
export function releaseAudio(): void {
  setPaused(false);
  player?.pause();
  player?.clearLockScreenControls();
  player?.remove();
  player = null;
}
