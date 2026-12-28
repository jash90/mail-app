import { getNetworkStateAsync, NetworkStateType } from 'expo-network';
import { Alert } from 'react-native';
import { createAbortError } from './abort';
import { isModelInstalled } from './modelFiles';
import { getVoiceModels, toMegabytes, VOICES, type VoiceModel } from './voices';

/** Without any connection the download itself says what is wrong. */
const NO_QUESTION_ON: (NetworkStateType | undefined)[] = [
  NetworkStateType.WIFI,
  NetworkStateType.ETHERNET,
  NetworkStateType.NONE,
];

/** The user's yes to models not downloaded yet, each good for one download. */
const agreedModels = new Set<string>();

/** Whether the download may cost the user mobile data they did not agree to. */
export async function needsConsent({ name }: VoiceModel): Promise<boolean> {
  if (agreedModels.has(name)) return false;
  const { type } = await getNetworkStateAsync();
  return !NO_QUESTION_ON.includes(type);
}

const ask = (title: string, message: string): Promise<boolean> =>
  new Promise((resolve) => {
    Alert.alert(
      title,
      message,
      [
        { text: 'Not now', style: 'cancel', onPress: () => resolve(false) },
        { text: 'Download', onPress: () => resolve(true) },
      ],
      { cancelable: true, onDismiss: () => resolve(false) },
    );
  });

/**
 * Asks before a download without Wi-Fi and fails with an AbortError after a
 * no. One yes covers all missing parts of the voice, because the one for the
 * other language may be needed later with the screen locked.
 */
export async function requireConsent(model: VoiceModel): Promise<void> {
  if (await needsConsent(model)) {
    const voice = VOICES.find((v) => getVoiceModels(v).includes(model))!;
    const missing: VoiceModel[] = [];
    for (const part of getVoiceModels(voice)) {
      if (!(await isModelInstalled(part))) missing.push(part);
    }
    const size = missing.reduce((sum, part) => sum + part.downloadSize, 0);
    const isAgreed = await ask(
      `Download ${voice.name} without Wi-Fi?`,
      `The voice takes up to ${toMegabytes(size)} MB of mobile data.`,
    );
    if (!isAgreed) throw createAbortError();
    missing.forEach(({ name }) => agreedModels.add(name));
  }
  agreedModels.delete(model.name);
}
