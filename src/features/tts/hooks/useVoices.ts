import { useEffect } from 'react';
import { useVoiceStore } from '@/src/shared/store/voiceStore';
import { deleteSpeechAudio } from '../services/deleteSpeechData';
import { endSpeech } from '../services/speak';
import {
  cancelInstall,
  deleteVoice,
  installVoice,
  refreshVoiceLibrary,
  useVoiceLibrary,
} from '../services/voiceLibrary';
import { getVoiceStatus } from '../services/voiceStatus';
import { resolveVoice, VOICES, type Voice } from '../services/voices';

/** Reading stops, so that nothing more is heard in the voice before. */
function setVoice({ id }: Voice): void {
  const { voiceId, setVoiceId } = useVoiceStore.getState();
  if (id !== resolveVoice(voiceId).id) endSpeech();
  setVoiceId(id);
}

/** A failure is shown with the voice, which then stays unchosen. */
const download = (voice: Voice): Promise<boolean> =>
  installVoice(voice).then(
    () => true,
    () => false,
  );

/** The voice is used once it is there, until then the one before stays. */
async function chooseVoice(voice: Voice): Promise<void> {
  const { isUsable } = getVoiceStatus(useVoiceLibrary.getState(), voice);
  if (isUsable || (await download(voice))) setVoice(voice);
}

/** The audio goes too. It is quickly made again for the voices that stay. */
async function removeVoice(voice: Voice): Promise<void> {
  await deleteSpeechAudio();
  await deleteVoice(voice);
}

/** The voices on offer, with the chosen one and what is on the phone. */
export function useVoices() {
  const chosenId = resolveVoice(useVoiceStore((s) => s.voiceId)).id;
  const library = useVoiceLibrary();

  useEffect(() => {
    refreshVoiceLibrary().catch(() => {});
  }, []);

  return {
    voices: VOICES.map((voice) => ({
      voice,
      isChosen: voice.id === chosenId,
      status: getVoiceStatus(library, voice),
    })),
    chooseVoice,
    download,
    cancelDownload: cancelInstall,
    removeVoice,
  };
}
