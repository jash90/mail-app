import RNFS from 'react-native-fs';
import SpeechEngine from '@/modules/speech-engine/src/SpeechEngineModule';
import {
  deleteAllAudio,
  deleteAudio,
  getAudioPath,
  limitAudio,
} from '@/src/features/tts/services/speechAudio';
import { synthesize } from '@/src/features/tts/services/speechEngine';
import { VOICES } from '@/src/features/tts/services/voices';
import { threadEvents } from '@/src/shared/services/threadEvents';

jest.mock('react-native-fs', () => ({
  CachesDirectoryPath: '/caches',
  DocumentDirectoryPath: '/documents',
  readDir: jest.fn(),
  unlink: jest.fn(() => Promise.resolve()),
  exists: jest.fn(() => Promise.resolve(false)),
}));
jest.mock('react-native-nitro-archive', () => ({ unpack: jest.fn() }));
jest.mock('@/modules/speech-engine/src/SpeechEngineModule', () => ({
  __esModule: true,
  default: {
    load: jest.fn(() => Promise.resolve()),
    unload: jest.fn(() => Promise.resolve()),
    synthesize: jest.fn(),
  },
}));

const fs = jest.mocked(RNFS);
const [piper, supertonic] = VOICES as [
  (typeof VOICES)[number],
  (typeof VOICES)[number],
];

const setFiles = (files: { name: string; size?: number; age?: number }[]) =>
  fs.readDir.mockResolvedValue(
    files.map(({ name, size = 1, age = 0 }) => ({
      name,
      path: `/caches/tts-audio/${name}`,
      size,
      mtime: new Date(1_000_000 - age),
    })) as Awaited<ReturnType<typeof RNFS.readDir>>,
  );

const deleted = () => fs.unlink.mock.calls.map(([path]) => path);

beforeEach(() => jest.clearAllMocks());

describe('getAudioPath', () => {
  const part = { text: 'Cześć', language: 'pl' as const, silenceAfter: 0 };
  const path = getAudioPath('18f', part, supertonic);

  it('is the same for the same sound', () => {
    expect(getAudioPath('18f', { ...part }, supertonic)).toBe(path);
  });

  it('never leads to the sound of another voice, text or language', () => {
    const paths = [
      path,
      getAudioPath('18f', part, piper),
      getAudioPath('18f', part, { ...supertonic, speaker: 5 }),
      getAudioPath('18f', { ...part, text: 'Cześć!' }, supertonic),
      getAudioPath('18f', { ...part, language: 'en' }, supertonic),
      getAudioPath('18f', { ...part, silenceAfter: 1 }, supertonic),
      getAudioPath('18a', part, supertonic),
    ];
    expect(new Set(paths).size).toBe(paths.length);
  });
});

describe('deleteAudio', () => {
  it('deletes all parts of the mail and nothing of another one', async () => {
    setFiles([
      { name: '18f-a.wav' },
      { name: '18f-b.wav' },
      { name: '18f1-a.wav' },
    ]);
    await deleteAudio('18f');
    expect([...new Set(deleted())]).toEqual([
      '/caches/tts-audio/18f-a.wav',
      '/caches/tts-audio/18f-b.wav',
    ]);
  });

  it('runs when a mail is removed, without any reading before', async () => {
    setFiles([{ name: '18f-a.wav' }]);
    threadEvents.emitAudioCleanup('18f');
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(deleted()).toContain('/caches/tts-audio/18f-a.wav');
  });
});

describe('deleting while a sentence is being made', () => {
  const PATH = '/caches/tts-audio/18f-late.wav';

  /** The engine cannot be stopped, so it writes the file after the deletion. */
  const startSentence = async () => {
    const log: string[] = [];
    let finish = () => {};
    jest.mocked(SpeechEngine.synthesize).mockImplementation(async () => {
      await new Promise<void>((resolve) => {
        finish = resolve;
      });
      log.push('written');
      return 1;
    });
    fs.unlink.mockImplementation(async (path) => {
      log.push(`deleted ${path}`);
    });
    const file = synthesize({
      part: { text: 'Cześć', language: 'pl', silenceAfter: 0 },
      voice: piper,
      path: PATH,
      signal: new AbortController().signal,
    });
    await new Promise((resolve) => setTimeout(resolve, 0));
    return { log, file, finish: () => finish() };
  };

  it.each([
    ['one mail', () => deleteAudio('18f'), PATH],
    ['everything', deleteAllAudio, '/caches/tts-audio'],
  ])('deletes %s once more afterwards', async (_what, remove, path) => {
    setFiles([{ name: '18f-late.wav' }]);
    const { log, file, finish } = await startSentence();
    const removal = remove();
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(log).toContain(`deleted ${path}`);
    finish();
    await Promise.all([file, removal]);
    expect(log.lastIndexOf(`deleted ${path}`)).toBeGreaterThan(
      log.indexOf('written'),
    );
  });
});

describe('limitAudio', () => {
  it('deletes the oldest files over the limit', async () => {
    setFiles([
      { name: 'old.wav', size: 50_000_000, age: 300 },
      { name: 'new.wav', size: 50_000_000, age: 100 },
      { name: 'middle.wav', size: 50_000_000, age: 200 },
    ]);
    await limitAudio();
    expect(deleted()).toEqual([
      '/documents/tts-cache',
      '/caches/tts-audio/old.wav',
    ]);
  });
});
