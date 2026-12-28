import { endSpeech } from './speak';
import { deleteAllAudio } from './speechAudio';
import { deleteAllVoices } from './voiceLibrary';

/** Stops the reading and deletes the audio, which says what is in the mail. */
export async function deleteSpeechAudio(): Promise<void> {
  endSpeech();
  await deleteAllAudio();
}

/** Also deletes the downloaded voices. */
export async function deleteSpeechData(): Promise<void> {
  await deleteSpeechAudio();
  await deleteAllVoices();
}
