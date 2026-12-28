import RNFS from 'react-native-fs';
import { unpack } from 'react-native-nitro-archive';
import { isAbortError } from '@/src/features/tts/services/abort';
import {
  getModelDirectory,
  installModel,
  isModelInstalled,
} from '@/src/features/tts/services/modelFiles';
import type { VoiceModel } from '@/src/features/tts/services/voices';

/** The phone's storage: sizes of files by path. */
const mockFiles = new Map<string, number>();

jest.mock('react-native-fs', () => ({
  DocumentDirectoryPath: '/documents',
  mkdir: jest.fn(() => Promise.resolve()),
  getFSInfo: jest.fn(),
  hash: jest.fn(),
  downloadFile: jest.fn(),
  stopDownload: jest.fn(),
  stat: jest.fn((path: string) =>
    mockFiles.has(path)
      ? Promise.resolve({ size: mockFiles.get(path) })
      : Promise.reject(new Error('missing')),
  ),
  unlink: jest.fn((path: string) => {
    for (const file of mockFiles.keys()) {
      if (file === path || file.startsWith(`${path}/`)) mockFiles.delete(file);
    }
    return Promise.resolve();
  }),
  moveFile: jest.fn((from: string, to: string) => {
    for (const [file, size] of [...mockFiles]) {
      if (!file.startsWith(`${from}/`)) continue;
      mockFiles.delete(file);
      mockFiles.set(file.replace(from, to), size);
    }
    return Promise.resolve();
  }),
}));
jest.mock('react-native-nitro-archive', () => ({ unpack: jest.fn() }));

const model: VoiceModel = {
  name: 'voice',
  kind: 'piper',
  modelFile: 'voice.onnx',
  sha256: 'good',
  downloadSize: 60,
  unpackedSize: 100,
  files: { 'voice.onnx': 90, 'tokens.txt': 10 },
};
const directory = getModelDirectory(model);
const fs = jest.mocked(RNFS);

const install = (signal = new AbortController().signal) => {
  const onProgress = jest.fn();
  const onUnpack = jest.fn();
  return {
    onProgress,
    onUnpack,
    result: installModel(model, { signal, onProgress, onUnpack }),
  };
};

const unpackInto = (sizes: Record<string, number>) =>
  jest.mocked(unpack).mockImplementation((_, target) => {
    for (const [file, size] of Object.entries(sizes)) {
      mockFiles.set(`${target}/voice/${file}`, size);
    }
    return Promise.resolve({ success: true }) as ReturnType<typeof unpack>;
  });

const settle = async () => {
  for (let i = 0; i < 30; i++) await Promise.resolve();
};

beforeEach(() => {
  mockFiles.clear();
  jest.clearAllMocks();
  fs.getFSInfo.mockResolvedValue({ freeSpace: 1e9, totalSpace: 1e10 });
  fs.hash.mockResolvedValue('good');
  fs.downloadFile.mockImplementation(({ toFile, progress }) => {
    mockFiles.set(toFile, 60);
    progress?.({ jobId: 1, contentLength: 60, bytesWritten: 30 });
    return {
      jobId: 1,
      promise: Promise.resolve({ jobId: 1, statusCode: 200, bytesWritten: 60 }),
    };
  });
  unpackInto(model.files);
});

describe('isModelInstalled', () => {
  it('needs every file with its exact size', async () => {
    expect(await isModelInstalled(model)).toBe(false);
    mockFiles.set(`${directory}/voice.onnx`, 90);
    expect(await isModelInstalled(model)).toBe(false);
    mockFiles.set(`${directory}/tokens.txt`, 10);
    expect(await isModelInstalled(model)).toBe(true);
    // An unpack that was cut short, as left by older versions of the app
    mockFiles.set(`${directory}/voice.onnx`, 42);
    expect(await isModelInstalled(model)).toBe(false);
  });
});

describe('installModel', () => {
  it('puts the voice in place and leaves nothing else', async () => {
    const { result, onProgress, onUnpack } = install();
    await result;
    expect(onProgress).toHaveBeenCalledWith(30);
    expect(onUnpack).toHaveBeenCalledTimes(1);
    expect([...mockFiles.keys()].sort()).toEqual([
      `${directory}/tokens.txt`,
      `${directory}/voice.onnx`,
    ]);
  });

  it('replaces a broken folder', async () => {
    mockFiles.set(`${directory}/voice.onnx`, 42);
    await install().result;
    expect(await isModelInstalled(model)).toBe(true);
  });

  it('refuses a file with another checksum', async () => {
    fs.hash.mockResolvedValue('bad');
    await expect(install().result).rejects.toThrow('damaged');
    expect(unpack).not.toHaveBeenCalled();
    expect(mockFiles.size).toBe(0);
  });

  it('refuses an unpack that ended early', async () => {
    unpackInto({ 'voice.onnx': 42 });
    await expect(install().result).rejects.toThrow('damaged');
    expect(mockFiles.size).toBe(0);
  });

  it('does not start without enough space', async () => {
    fs.getFSInfo.mockResolvedValue({ freeSpace: 1000, totalSpace: 1e10 });
    await expect(install().result).rejects.toThrow('free space');
    expect(fs.downloadFile).not.toHaveBeenCalled();
  });

  it('tells about a failed download', async () => {
    fs.downloadFile.mockReturnValue({
      jobId: 1,
      promise: Promise.resolve({ jobId: 1, statusCode: 404, bytesWritten: 0 }),
    });
    await expect(install().result).rejects.toThrow('could not be downloaded');
  });

  it('gives up a download that stands still', async () => {
    jest.useFakeTimers();
    fs.downloadFile.mockReturnValue({
      jobId: 7,
      promise: new Promise(() => {}),
    });
    const outcome = install().result.catch((error: Error) => error.message);
    await jest.advanceTimersByTimeAsync(30_000);
    expect(await outcome).toContain('could not be downloaded');
    expect(fs.stopDownload).toHaveBeenCalledWith(7);
    jest.useRealTimers();
  });

  it('stops the download when it is cancelled', async () => {
    fs.downloadFile.mockReturnValue({
      jobId: 7,
      promise: new Promise(() => {}),
    });
    const caller = new AbortController();
    const outcome = install(caller.signal).result.catch(isAbortError);
    await settle();
    caller.abort();
    expect(await outcome).toBe(true);
    expect(fs.stopDownload).toHaveBeenCalledWith(7);
    expect(mockFiles.size).toBe(0);
  });
});
