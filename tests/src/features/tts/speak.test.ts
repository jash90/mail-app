import RNFS from 'react-native-fs';
import SpeechEngine from '@/modules/speech-engine/src/SpeechEngineModule';
import { abortable, isAbortError } from '@/src/features/tts/services/abort';
import { playAudio } from '@/src/features/tts/services/audioOutput';
import { requireConsent } from '@/src/features/tts/services/downloadConsent';
import { isModelInstalled } from '@/src/features/tts/services/modelFiles';
import { prepareSpeech, speak } from '@/src/features/tts/services/speak';
import { unloadVoice } from '@/src/features/tts/services/speechEngine';
import { VOICES } from '@/src/features/tts/services/voices';
import { useVoiceStore } from '@/src/shared/store/voiceStore';

const mockAudioFiles = new Set<string>();

jest.mock('react-native-fs', () => ({
  CachesDirectoryPath: '/caches',
  DocumentDirectoryPath: '/documents',
  exists: jest.fn((path: string) => Promise.resolve(mockAudioFiles.has(path))),
  unlink: jest.fn((path: string) => {
    mockAudioFiles.delete(path);
    return Promise.resolve();
  }),
}));
jest.mock('@/src/features/tts/services/modelFiles', () => ({
  isModelInstalled: jest.fn(() => Promise.resolve(true)),
  getModelDirectory: ({ name }: { name: string }) => `/models/${name}`,
}));
jest.mock('@/modules/speech-engine/src/SpeechEngineModule', () => ({
  __esModule: true,
  default: {
    load: jest.fn(() => Promise.resolve()),
    unload: jest.fn(() => Promise.resolve()),
    synthesize: jest.fn((_text: string, path: string) => {
      mockAudioFiles.add(path);
      return Promise.resolve(1);
    }),
  },
}));
jest.mock('@/src/features/tts/services/downloadConsent', () => ({
  needsConsent: jest.fn(() => Promise.resolve(true)),
  requireConsent: jest.fn(() => Promise.reject(new Error('asked'))),
}));
jest.mock('@/src/features/tts/services/audioOutput', () => ({
  playAudio: jest.fn((_path: string, { onSound }: { onSound: () => void }) => {
    onSound();
    return Promise.resolve();
  }),
  clearPause: jest.fn(),
  releaseAudio: jest.fn(),
}));

const engine = jest.mocked(SpeechEngine);
const play = jest.mocked(playAudio);
const [piper, supertonic] = VOICES.map(({ id }) => id) as [string, string];

const speech = {
  id: '18f',
  text: 'Pierwsze zdanie jest tutaj. Drugie zdanie jest zaraz za nim.',
  language: 'pl' as const,
};
const read = (signal = new AbortController().signal) =>
  speak(speech, { signal });
const playedPaths = () => play.mock.calls.map(([path]) => path);

beforeEach(async () => {
  await unloadVoice();
  jest.clearAllMocks();
  mockAudioFiles.clear();
  useVoiceStore.setState({ voiceId: null });
  jest.spyOn(console, 'info').mockImplementation(() => {});
});

describe('speak', () => {
  it('makes and plays the sentences in order', async () => {
    await read();
    expect(engine.load).toHaveBeenCalledTimes(1);
    expect(engine.synthesize.mock.calls.map(([text]) => text)).toEqual([
      'Pierwsze zdanie jest tutaj.',
      'Drugie zdanie jest zaraz za nim.',
    ]);
    expect(playedPaths()).toEqual([...mockAudioFiles]);
  });

  it('has the pauses in the audio, not in timers', async () => {
    await read();
    expect(
      engine.synthesize.mock.calls.map(([, , options]) => options.silenceAfter),
    ).toEqual([0.35, 1]);
  });

  it('uses the audio made before in the same voice', async () => {
    await read();
    await read();
    expect(engine.synthesize).toHaveBeenCalledTimes(2);
    expect(play).toHaveBeenCalledTimes(4);
  });

  it('never plays the audio of the voice before, there and back', async () => {
    useVoiceStore.setState({ voiceId: supertonic });
    await read();
    useVoiceStore.setState({ voiceId: piper });
    await read();
    const [first, second, third, fourth] = playedPaths();
    expect([first, second]).not.toContain(third);
    expect([first, second]).not.toContain(fourth);
    expect(engine.load.mock.calls.map(([{ kind }]) => kind)).toEqual([
      'supertonic',
      'piper',
    ]);

    useVoiceStore.setState({ voiceId: supertonic });
    await read();
    expect(playedPaths().slice(4)).toEqual([first, second]);
  });

  it('never runs two jobs of the engine at the same time', async () => {
    let running = 0;
    let mostRunning = 0;
    const work = async () => {
      running += 1;
      mostRunning = Math.max(mostRunning, running);
      await new Promise((resolve) => setTimeout(resolve, 1));
      running -= 1;
    };
    engine.load.mockImplementation(work);
    engine.unload.mockImplementation(work);
    engine.synthesize.mockImplementation(async () => {
      await work();
      return 1;
    });
    const signal = new AbortController().signal;
    await Promise.allSettled([
      speak(speech, { signal, voice: VOICES[0] }),
      speak({ ...speech, language: 'en' }, { signal, voice: VOICES[1] }),
      unloadVoice(),
      speak({ ...speech, id: 'other' }, { signal, voice: VOICES[1] }),
    ]);
    expect(mostRunning).toBe(1);
  });

  it('ends the text before with an AbortError when a new one is read', async () => {
    const isHeard = new Promise<void>((resolve) => {
      play.mockImplementationOnce((_path, { signal }) => {
        resolve();
        return abortable(new Promise(() => {}), signal);
      });
    });
    const first = read().catch(isAbortError);
    await isHeard;
    await speak(
      { ...speech, id: 'sample' },
      { signal: new AbortController().signal },
    );
    expect(await first).toBe(true);
    expect(playedPaths()).toHaveLength(3);
  });

  it('makes a file again after it could not be played', async () => {
    play.mockRejectedValueOnce(new Error('broken file'));
    await expect(read()).rejects.toThrow('broken file');
    const [broken] = playedPaths();
    expect(mockAudioFiles.has(broken!)).toBe(false);
    expect(RNFS.unlink).toHaveBeenCalledWith(broken);
  });

  it('explains when the voice cannot read', async () => {
    engine.synthesize.mockRejectedValueOnce(new Error('ERR_SPEECH_FAILED'));
    await expect(read()).rejects.toThrow(
      'The voice could not read this summary.',
    );
  });

  it('does nothing for a text that has no words', async () => {
    await speak(
      { ...speech, text: '🎉' },
      { signal: new AbortController().signal },
    );
    expect(play).not.toHaveBeenCalled();
  });
});

describe('prepareSpeech', () => {
  const prepare = () => prepareSpeech(speech, new AbortController().signal);

  it('makes the audio without playing it', async () => {
    await prepare();
    expect(engine.synthesize).toHaveBeenCalledTimes(2);
    expect(play).not.toHaveBeenCalled();
  });

  it('leaves the question about a download to the moment of reading', async () => {
    jest.mocked(isModelInstalled).mockResolvedValueOnce(false);
    await prepare();
    expect(requireConsent).not.toHaveBeenCalled();
    expect(engine.synthesize).not.toHaveBeenCalled();
  });
});
