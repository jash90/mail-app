import RNFS from 'react-native-fs';
import {
  deleteAudio,
  getAudioPath,
  limitAudio,
} from '@/src/features/tts/services/speechAudio';
import { VOICES } from '@/src/features/tts/services/voices';
import { threadEvents } from '@/src/shared/services/threadEvents';

jest.mock('react-native-fs', () => ({
  CachesDirectoryPath: '/caches',
  DocumentDirectoryPath: '/documents',
  readDir: jest.fn(),
  unlink: jest.fn(() => Promise.resolve()),
}));

const fs = jest.mocked(RNFS);
const [supertonic, piper] = VOICES as [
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
    expect(deleted()).toEqual([
      '/caches/tts-audio/18f-a.wav',
      '/caches/tts-audio/18f-b.wav',
    ]);
  });

  it('runs when a mail is removed, without any reading before', async () => {
    setFiles([{ name: '18f-a.wav' }]);
    threadEvents.emitAudioCleanup('18f');
    await new Promise((resolve) => setTimeout(resolve, 0));
    expect(deleted()).toEqual(['/caches/tts-audio/18f-a.wav']);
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
