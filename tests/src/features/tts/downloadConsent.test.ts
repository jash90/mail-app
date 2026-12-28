import { getNetworkStateAsync, NetworkStateType } from 'expo-network';
import { Alert } from 'react-native';
import { isAbortError } from '@/src/features/tts/services/abort';
import { installModel } from '@/src/features/tts/services/modelFiles';
import {
  installVoice,
  isModelAtHand,
  requireModel,
} from '@/src/features/tts/services/voiceLibrary';
import { resolveVoice } from '@/src/features/tts/services/voices';

const mockInstalled = new Set<string>();

jest.mock('expo-network', () => ({
  ...jest.requireActual('expo-network/src/Network.types'),
  getNetworkStateAsync: jest.fn(),
}));
jest.mock('@/src/features/tts/services/modelFiles', () => ({
  isModelInstalled: jest.fn(({ name }: { name: string }) =>
    Promise.resolve(mockInstalled.has(name)),
  ),
  installModel: jest.fn(({ name }: { name: string }) => {
    mockInstalled.add(name);
    return Promise.resolve();
  }),
}));
jest.mock('@/src/features/tts/services/speechEngine', () => ({}));

const piper = resolveVoice('piper-medium');
const supertonic = resolveVoice('supertonic-3-f1');
const ask = jest.spyOn(Alert, 'alert');

const connectTo = (type: NetworkStateType) =>
  jest.mocked(getNetworkStateAsync).mockResolvedValue({ type });

const answer = (label: 'Download' | 'Not now') =>
  ask.mockImplementationOnce((_title, _message, buttons) =>
    buttons?.find(({ text }) => text === label)?.onPress?.(),
  );

beforeEach(() => {
  mockInstalled.clear();
  jest.clearAllMocks();
});

describe('downloading a voice', () => {
  it.each([NetworkStateType.WIFI, NetworkStateType.ETHERNET])(
    'does not ask on %s',
    async (type) => {
      connectTo(type);
      await installVoice(piper);
      expect(ask).not.toHaveBeenCalled();
      expect(installModel).toHaveBeenCalledTimes(2);
    },
  );

  it('does not ask offline, where the download says what is wrong', async () => {
    connectTo(NetworkStateType.NONE);
    await requireModel(piper, 'pl');
    expect(ask).not.toHaveBeenCalled();
    expect(installModel).toHaveBeenCalledTimes(1);
  });

  it.each([NetworkStateType.CELLULAR, NetworkStateType.UNKNOWN])(
    'downloads nothing on %s without a yes, and asks again the next time',
    async (type) => {
      connectTo(type);
      answer('Not now');
      expect(await requireModel(piper, 'pl').catch(isAbortError)).toBe(true);
      expect(installModel).not.toHaveBeenCalled();

      answer('Download');
      await requireModel(piper, 'pl');
      expect(installModel).toHaveBeenCalledTimes(1);
      expect(ask).toHaveBeenCalledTimes(2);
    },
  );

  it('takes a closed question for a no', async () => {
    connectTo(NetworkStateType.CELLULAR);
    ask.mockImplementationOnce((_title, _message, _buttons, options) =>
      options?.onDismiss?.(),
    );
    expect(await requireModel(piper, 'pl').catch(isAbortError)).toBe(true);
    expect(installModel).not.toHaveBeenCalled();
  });

  it('asks once for all parts of a voice and says how big they are', async () => {
    connectTo(NetworkStateType.CELLULAR);
    answer('Download');
    await requireModel(piper, 'pl');
    await requireModel(piper, 'en');
    expect(ask).toHaveBeenCalledTimes(1);
    expect(ask.mock.calls[0]?.slice(0, 2).join(' ')).toMatch(/Piper.*134 MB/s);
    expect(installModel).toHaveBeenCalledTimes(2);
  });

  it('counts only the parts that are missing', async () => {
    connectTo(NetworkStateType.CELLULAR);
    mockInstalled.add(piper.models.pl.name);
    answer('Download');
    await requireModel(piper, 'en');
    expect(ask.mock.calls[0]?.[1]).toContain('67 MB');
  });

  it('uses a yes for one download only', async () => {
    connectTo(NetworkStateType.CELLULAR);
    answer('Download');
    await installVoice(supertonic);
    mockInstalled.clear();
    answer('Not now');
    expect(await installVoice(supertonic).catch(isAbortError)).toBe(true);
    expect(installModel).toHaveBeenCalledTimes(1);
  });
});

describe('isModelAtHand', () => {
  it('is true for a downloaded part and for one that needs no question', async () => {
    connectTo(NetworkStateType.CELLULAR);
    expect(await isModelAtHand(supertonic, 'pl')).toBe(false);
    mockInstalled.add(supertonic.models.pl.name);
    expect(await isModelAtHand(supertonic, 'pl')).toBe(true);

    mockInstalled.clear();
    connectTo(NetworkStateType.WIFI);
    expect(await isModelAtHand(supertonic, 'pl')).toBe(true);
    expect(ask).not.toHaveBeenCalled();
  });
});
