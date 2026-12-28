import RNFS from 'react-native-fs';
import { unpack } from 'react-native-nitro-archive';
import { TTSError } from '@/src/shared/services/errors';
import { abortable, isAbortError, throwIfAborted } from './abort';
import { getModelUrl, type VoiceModel } from './voices';

const MODELS_DIR = `${RNFS.DocumentDirectoryPath}/tts-model`;

/** Give up when no data came for this long. Android itself waits for ever. */
const STALL_TIMEOUT_MS = 30_000;

/** Left free, so that the phone does not run out of space. */
const SPARE_BYTES = 100_000_000;

interface InstallOptions {
  signal: AbortSignal;
  onProgress: (receivedBytes: number) => void;
  onUnpack: () => void;
}

export const getModelDirectory = ({ name }: VoiceModel): string =>
  `${MODELS_DIR}/${name}`;

const remove = (path: string): Promise<void> =>
  RNFS.unlink(path).catch(() => {});

/** Whether every file is there and whole. An unpack may have been cut short. */
export function isModelInstalled(model: VoiceModel): Promise<boolean> {
  return hasAllFiles(getModelDirectory(model), model);
}

async function hasAllFiles(
  directory: string,
  { files }: VoiceModel,
): Promise<boolean> {
  const checks = Object.entries(files).map(async ([file, size]) => {
    try {
      return Number((await RNFS.stat(`${directory}/${file}`)).size) === size;
    } catch {
      return false;
    }
  });
  return (await Promise.all(checks)).every(Boolean);
}

async function requireSpace(model: VoiceModel): Promise<void> {
  const needed = model.downloadSize + model.unpackedSize + SPARE_BYTES;
  const { freeSpace } = await RNFS.getFSInfo();
  if (freeSpace >= needed) return;
  throw new TTSError(
    'MODEL_NOT_DOWNLOADED',
    `The voice needs ${Math.ceil(needed / 1_000_000)} MB of free space.`,
  );
}

async function download(
  model: VoiceModel,
  toFile: string,
  { signal, onProgress }: InstallOptions,
): Promise<void> {
  const stalled = new AbortController();
  let timer: ReturnType<typeof setTimeout>;
  const restartTimer = () => {
    clearTimeout(timer);
    timer = setTimeout(() => stalled.abort(), STALL_TIMEOUT_MS);
  };
  restartTimer();

  const { jobId, promise } = RNFS.downloadFile({
    fromUrl: getModelUrl(model),
    toFile,
    connectionTimeout: 15_000,
    readTimeout: STALL_TIMEOUT_MS,
    progressInterval: 250,
    begin: restartTimer,
    progress: ({ bytesWritten }) => {
      restartTimer();
      onProgress(bytesWritten);
    },
  });

  try {
    const { statusCode } = await abortable(
      abortable(promise, signal),
      stalled.signal,
    );
    if (statusCode !== 200) throw new Error(`HTTP ${statusCode}`);
  } catch (error) {
    RNFS.stopDownload(jobId);
    throwIfAborted(signal);
    throw new TTSError(
      'MODEL_NOT_DOWNLOADED',
      'The voice could not be downloaded. Check the connection and try again.',
      error,
    );
  } finally {
    clearTimeout(timer!);
  }
}

/**
 * Downloads a voice, checks it and puts it in place. The folder appears under
 * its name only at the end, so a half-made one is never taken for a voice.
 */
export async function installModel(
  model: VoiceModel,
  options: InstallOptions,
): Promise<void> {
  const { signal, onUnpack } = options;
  const archive = `${MODELS_DIR}/${model.name}.tar.bz2`;
  const unpacked = `${MODELS_DIR}/unpacking-${model.name}`;
  const damaged = (cause?: unknown) =>
    new TTSError(
      'MODEL_NOT_DOWNLOADED',
      'The downloaded voice is damaged. Try again.',
      cause,
    );

  await RNFS.mkdir(MODELS_DIR, { NSURLIsExcludedFromBackupKey: true });
  await Promise.all([remove(archive), remove(unpacked)]);
  try {
    // An old or broken folder is of no use, and its space may be needed
    await remove(getModelDirectory(model));
    await requireSpace(model);
    await download(model, archive, options);
    onUnpack();
    if ((await RNFS.hash(archive, 'sha256')) !== model.sha256) throw damaged();
    throwIfAborted(signal);
    const { success, errorMessage } = await unpack(archive, unpacked, true);
    const directory = `${unpacked}/${model.name}`;
    if (!success || !(await hasAllFiles(directory, model))) {
      throw damaged(errorMessage);
    }
    throwIfAborted(signal);
    await RNFS.moveFile(directory, getModelDirectory(model));
  } catch (error) {
    if (error instanceof TTSError || isAbortError(error)) throw error;
    throw damaged(error);
  } finally {
    await Promise.all([remove(archive), remove(unpacked)]);
  }
}

export const deleteModel = (model: VoiceModel): Promise<void> =>
  remove(getModelDirectory(model));

export const deleteAllModels = (): Promise<void> => remove(MODELS_DIR);
