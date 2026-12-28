import type { VoiceLibrary } from '@/src/features/tts/services/voiceLibrary';
import { getVoiceStatus } from '@/src/features/tts/services/voiceStatus';
import {
  DEFAULT_VOICE,
  getVoiceModels,
  resolveVoice,
  VOICES,
} from '@/src/features/tts/services/voices';

jest.mock('@/src/features/tts/services/voiceLibrary', () => ({}));

const supertonic = resolveVoice('supertonic-3-f1');
const piper = resolveVoice('piper-medium');
const [supertonicModel] = getVoiceModels(supertonic);
const [polish, english] = getVoiceModels(piper);

describe('voices', () => {
  it('offers Piper first and Supertonic', () => {
    expect(VOICES.map(({ name }) => name)).toEqual(['Piper', 'Supertonic']);
    expect(getVoiceModels(supertonic)).toHaveLength(1);
    expect(getVoiceModels(piper)).toHaveLength(2);
  });

  it('uses the default without a choice or for an unknown one', () => {
    expect(DEFAULT_VOICE).toBe(piper);
    expect(resolveVoice(null)).toBe(DEFAULT_VOICE);
    expect(resolveVoice('no-longer-offered')).toBe(DEFAULT_VOICE);
  });
});

describe('getVoiceStatus', () => {
  const read = (library: VoiceLibrary, voice = piper) =>
    getVoiceStatus(library, voice);

  it('says nothing before the storage was checked', () => {
    expect(read({})).toMatchObject({
      label: '',
      isUsable: false,
      isComplete: false,
      isInstalling: false,
    });
  });

  it('shows the size of what is missing', () => {
    const missing = { isInstalled: false };
    expect(
      read({ [polish!.name]: missing, [english!.name]: missing }).label,
    ).toBe('Not downloaded, 134 MB');
    expect(
      read({ [polish!.name]: { isInstalled: true }, [english!.name]: missing }),
    ).toMatchObject({
      label: 'Partly downloaded, 67 MB missing',
      isUsable: true,
      isComplete: false,
    });
  });

  it('counts the download and then unpacks', () => {
    const { name } = supertonicModel!;
    expect(
      read({ [name]: { received: 58_000_000 } }, supertonic),
    ).toMatchObject({
      label: 'Downloading 45%, 58 of 129 MB',
      isInstalling: true,
    });
    expect(read({ [name]: { isUnpacking: true } }, supertonic)).toMatchObject({
      label: 'Unpacking…',
      isInstalling: true,
    });
    expect(read({ [name]: { isInstalled: true } }, supertonic)).toMatchObject({
      label: 'Downloaded, 129 MB',
      isComplete: true,
      isInstalling: false,
    });
  });

  it('shows why a download failed until it is tried again', () => {
    const failed = { isInstalled: false, error: 'No connection' };
    expect(read({ [polish!.name]: failed })).toMatchObject({
      label: 'No connection',
      hasFailed: true,
    });
    expect(
      read({ [polish!.name]: failed, [english!.name]: { received: 0 } })
        .hasFailed,
    ).toBe(false);
  });
});
