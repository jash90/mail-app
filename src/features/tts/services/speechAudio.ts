import RNFS from 'react-native-fs';
import { threadEvents } from '@/src/shared/services/threadEvents';
import { enqueue, type SpeechPart } from './speechEngine';
import type { Voice } from './voices';

const AUDIO_DIR = `${RNFS.CachesDirectoryPath}/tts-audio`;

/** Older versions kept the audio here, where it was part of phone backups. */
const FORMER_AUDIO_DIR = `${RNFS.DocumentDirectoryPath}/tts-cache`;

/** About 20 minutes of speech. */
const MAX_BYTES = 120_000_000;

const toFileName = (id: string): string => id.replace(/[^a-zA-Z0-9]/g, '_');

/** cyrb53, enough to tell texts apart and never used for safety. */
function hash(text: string): string {
  let a = 0xdeadbeef;
  let b = 0x41c6ce57;
  for (let i = 0; i < text.length; i++) {
    const code = text.charCodeAt(i);
    a = Math.imul(a ^ code, 2654435761);
    b = Math.imul(b ^ code, 1597334677);
  }
  a =
    Math.imul(a ^ (a >>> 16), 2246822507) ^
    Math.imul(b ^ (b >>> 13), 3266489909);
  b =
    Math.imul(b ^ (b >>> 16), 2246822507) ^
    Math.imul(a ^ (a >>> 13), 3266489909);
  return (4294967296 * (2097151 & b) + (a >>> 0)).toString(36);
}

/**
 * The file depends on everything that changes the sound, so another voice or
 * a new summary never plays what was made before.
 */
export function getAudioPath(
  id: string,
  { text, language, silenceAfter }: SpeechPart,
  { id: voiceId, speaker, steps }: Voice,
): string {
  const key = hash(
    [voiceId, speaker, steps, language, silenceAfter, text].join('\n'),
  );
  return `${AUDIO_DIR}/${toFileName(id)}-${key}.wav`;
}

/**
 * A sentence that is being made cannot be stopped and is written after the
 * deletion, so it is deleted when the engine is done with it.
 */
async function deleteNowAndLater(remove: () => Promise<void>): Promise<void> {
  await remove();
  await enqueue(remove);
}

async function unlinkParts(id: string): Promise<void> {
  const files = await RNFS.readDir(AUDIO_DIR).catch(() => []);
  const prefix = `${toFileName(id)}-`;
  await Promise.all(
    files
      .filter(({ name }) => name.startsWith(prefix))
      .map(({ path }) => RNFS.unlink(path).catch(() => {})),
  );
}

export const deleteAudio = (id: string): Promise<void> =>
  deleteNowAndLater(() => unlinkParts(id));

async function unlinkAll(): Promise<void> {
  await Promise.all(
    [AUDIO_DIR, FORMER_AUDIO_DIR].map((directory) =>
      RNFS.unlink(directory).catch(() => {}),
    ),
  );
}

export const deleteAllAudio = (): Promise<void> => deleteNowAndLater(unlinkAll);

/** Deletes the oldest files when together they take too much space. */
export async function limitAudio(): Promise<void> {
  RNFS.unlink(FORMER_AUDIO_DIR).catch(() => {});
  const files = await RNFS.readDir(AUDIO_DIR).catch(() => []);
  const newestFirst = [...files].sort(
    (a, b) => (b.mtime?.getTime() ?? 0) - (a.mtime?.getTime() ?? 0),
  );
  let total = 0;
  for (const { path, size } of newestFirst) {
    total += Number(size);
    if (total > MAX_BYTES) await RNFS.unlink(path).catch(() => {});
  }
}

// The audio of a mail says what is in it, so it goes when the mail goes, even
// if nothing was read aloud since the app was started
threadEvents.onAudioCleanup((threadId) => {
  deleteAudio(threadId).catch(() => {});
});
