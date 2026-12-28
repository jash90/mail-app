import RNFS from 'react-native-fs';
import SpeechEngine from '@/modules/speech-engine/src/SpeechEngineModule';
import { TTSError } from '@/src/shared/services/errors';
import { acquireSpeech } from '@/src/shared/services/resourceLock';
import { throwIfAborted } from './abort';
import { getModelDirectory } from './modelFiles';
import type { SpeechLanguage, Voice, VoiceModel } from './voices';

/** A voice takes hundreds of megabytes of memory, so it does not stay long. */
const UNLOAD_AFTER_MS = 60_000;

/** The fastest on a Pixel 9a. More threads only make Supertonic slower. */
const THREADS: Record<VoiceModel['kind'], number> = { piper: 4, supertonic: 2 };

export interface SpeechPart {
  text: string;
  language: SpeechLanguage;
  /** Seconds of silence that belong to the end of the part. */
  silenceAfter: number;
}

interface SynthesisRequest {
  part: SpeechPart;
  voice: Voice;
  path: string;
  signal: AbortSignal;
}

let loadedModel: string | null = null;
let unloadTimer: ReturnType<typeof setTimeout> | undefined;
let lastJob: Promise<unknown> = Promise.resolve();

/** One job at a time, or a voice could be changed while it still reads. */
export function enqueue<T>(job: () => Promise<T>): Promise<T> {
  const result = lastJob.then(job);
  lastJob = result.catch(() => {});
  return result;
}

async function load(model: VoiceModel): Promise<void> {
  if (loadedModel === model.name) return;
  loadedModel = null;
  try {
    await SpeechEngine.load({
      kind: model.kind,
      directory: getModelDirectory(model),
      modelFile: model.modelFile,
      threads: THREADS[model.kind],
    });
  } catch (error) {
    throw new TTSError(
      'MODEL_LOAD_FAILED',
      'The voice could not be opened. Delete it in Settings and download it again.',
      error,
    );
  }
  loadedModel = model.name;
}

/** Makes the audio file, unless it is there from an earlier time. */
export function synthesize({
  part: { text, language, silenceAfter },
  voice,
  path,
  signal,
}: SynthesisRequest): Promise<string> {
  return enqueue(async () => {
    throwIfAborted(signal);
    if (await RNFS.exists(path)) return path;

    const release = await acquireSpeech(signal);
    clearTimeout(unloadTimer);
    try {
      await load(voice.models[language]);
      throwIfAborted(signal);
      await SpeechEngine.synthesize(text, path, {
        language,
        speaker: voice.speaker,
        steps: voice.steps,
        silenceAfter,
      }).catch((error: unknown) => {
        throw new TTSError(
          'SYNTHESIS_FAILED',
          'The voice could not read this summary.',
          error,
        );
      });
      return path;
    } finally {
      release();
      unloadTimer = setTimeout(() => {
        unloadVoice().catch(() => {});
      }, UNLOAD_AFTER_MS);
    }
  });
}

/** Frees the memory of the voice after the current sentence is finished. */
export function unloadVoice(): Promise<void> {
  clearTimeout(unloadTimer);
  return enqueue(async () => {
    if (!loadedModel) return;
    loadedModel = null;
    await SpeechEngine.unload();
  });
}
