import { AppState } from 'react-native';
import RNFS from 'react-native-fs';
import { useVoiceStore } from '@/src/shared/store/voiceStore';
import { isAbortError } from './abort';
import { clearPause, playAudio, releaseAudio } from './audioOutput';
import { getAudioPath, limitAudio } from './speechAudio';
import { synthesize, unloadVoice } from './speechEngine';
import { getPauseAfter, splitSpeech } from './speechParts';
import { toSpeechText } from './speechText';
import { isModelAtHand, requireModel } from './voiceLibrary';
import { resolveVoice, type SpeechLanguage, type Voice } from './voices';

export interface Speech {
  /** The audio is deleted by this ID, for a mail it is the ID of its thread. */
  id: string;
  text: string;
  language: SpeechLanguage;
}

interface SpeakOptions {
  signal: AbortSignal;
  /** Another voice than the chosen one, for a sample. */
  voice?: Voice;
  /** Called with true while the next part is not ready to be heard. */
  onWaiting?: (isWaiting: boolean) => void;
}

/** The choice is read from storage, which may still be going on at startup. */
async function getChosenVoice(): Promise<Voice> {
  const { persist, getState } = useVoiceStore;
  if (!persist.hasHydrated()) await persist.rehydrate();
  return resolveVoice(getState().voiceId);
}

/** Starts to make all parts, in the order in which they will be heard. */
async function makeAudio(
  { id, text, language }: Speech,
  signal: AbortSignal,
  voice?: Voice,
): Promise<Promise<string>[]> {
  const reader = voice ?? (await getChosenVoice());
  const { kind } = await requireModel(reader, language, signal);
  const texts = splitSpeech(toSpeechText(text, language), kind);
  return texts.map((partText, index) => {
    const part = {
      text: partText,
      language,
      // In the audio, because Android stops timers when the app is not in front
      silenceAfter: getPauseAfter(partText, index === texts.length - 1),
    };
    const path = getAudioPath(id, part, reader);
    const file = synthesize({ part, voice: reader, path, signal });
    // Whoever waits for this part gets the error, until then it is not lost
    file.catch(() => {});
    return file;
  });
}

let stopCurrent: (() => void) | null = null;

/**
 * Reads a text aloud and settles when it was read to the end. Only one text is
 * read at a time: a new one fails the current one with an AbortError.
 */
export async function speak(
  speech: Speech,
  { signal, voice, onWaiting }: SpeakOptions,
): Promise<void> {
  stopCurrent?.();
  clearPause();
  const startedAt = Date.now();
  let isHeard = false;
  const controller = new AbortController();
  const stop = () => controller.abort();
  stopCurrent = stop;
  signal.addEventListener('abort', stop);
  if (signal.aborted) stop();

  try {
    onWaiting?.(true);
    const parts = await makeAudio(speech, controller.signal, voice);
    for (const part of parts) {
      const timer = setTimeout(() => onWaiting?.(true), 300);
      const path = await part.finally(() => clearTimeout(timer));
      try {
        await playAudio(path, {
          signal: controller.signal,
          onSound: () => {
            onWaiting?.(false);
            if (isHeard) return;
            isHeard = true;
            console.info(`[TTS] Sound after ${Date.now() - startedAt} ms`);
          },
        });
      } catch (error) {
        // The file itself may be broken, so the next try makes a new one
        if (!isAbortError(error)) await RNFS.unlink(path).catch(() => {});
        throw error;
      }
    }
  } finally {
    stop();
    signal.removeEventListener('abort', stop);
    if (stopCurrent === stop) stopCurrent = null;
  }
}

/** Makes the audio ahead of time, so that the next text starts at once. */
export async function prepareSpeech(
  speech: Speech,
  signal: AbortSignal,
): Promise<void> {
  const voice = await getChosenVoice();
  // A question about the download waits until this text is to be heard
  if (!(await isModelAtHand(voice, speech.language))) return;
  await Promise.all(await makeAudio(speech, signal, voice));
}

/** Silences whatever is being read and lets other apps play again. */
export function endSpeech(): void {
  stopCurrent?.();
  releaseAudio();
  limitAudio().catch(() => {});
  if (AppState.currentState !== 'active') unloadVoice().catch(() => {});
}

// In the background no timer runs that would free the memory later
AppState.addEventListener('change', (state) => {
  if (state === 'background' && !stopCurrent) unloadVoice().catch(() => {});
});
