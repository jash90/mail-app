import { create } from 'zustand';
import { getErrorMessage } from '@/src/shared/services/errors';
import { isAbortError, throwIfAborted } from './abort';
import { needsConsent, requireConsent } from './downloadConsent';
import {
  deleteAllModels,
  deleteModel,
  installModel,
  isModelInstalled,
} from './modelFiles';
import { SharedTask } from './sharedTask';
import { unloadVoice } from './speechEngine';
import {
  getVoiceModels,
  VOICES,
  type SpeechLanguage,
  type Voice,
  type VoiceModel,
} from './voices';

/** What is known about a model. Empty until the phone's storage was checked. */
export interface ModelState {
  isInstalled?: boolean;
  /** Bytes received, while it is being downloaded. */
  received?: number;
  isUnpacking?: boolean;
  error?: string;
}

export type VoiceLibrary = Record<string, ModelState>;

/** The state of each model by its name, shared by Settings and the player. */
export const useVoiceLibrary = create<VoiceLibrary>()(() => ({}));

const setModelState = (model: VoiceModel, state: ModelState): void =>
  useVoiceLibrary.setState({ [model.name]: state });

const installs = new Map<string, SharedTask<void>>();

async function install(model: VoiceModel, signal: AbortSignal): Promise<void> {
  if (await isModelInstalled(model)) {
    setModelState(model, { isInstalled: true });
    return;
  }
  await requireConsent(model);
  throwIfAborted(signal);
  // The work of a cancelled download may end after a new one has begun
  const report = (state: ModelState) => {
    if (!signal.aborted) setModelState(model, state);
  };
  signal.addEventListener('abort', () =>
    setModelState(model, { isInstalled: false }),
  );
  report({ received: 0 });
  try {
    await installModel(model, {
      signal,
      onProgress: (received) => report({ received }),
      onUnpack: () => report({ isUnpacking: true }),
    });
    report({ isInstalled: true });
  } catch (error) {
    const reason = isAbortError(error) ? undefined : getErrorMessage(error);
    report({ isInstalled: false, error: reason });
    throw error;
  }
}

function getInstall(model: VoiceModel): SharedTask<void> {
  let task = installs.get(model.name);
  if (!task) {
    task = new SharedTask((signal) => install(model, signal));
    installs.set(model.name, task);
  }
  return task;
}

/** Downloads the part of a voice for one language, unless it is there. */
export async function requireModel(
  voice: Voice,
  language: SpeechLanguage,
  signal?: AbortSignal,
): Promise<VoiceModel> {
  const model = voice.models[language];
  await getInstall(model).join(signal);
  return model;
}

/** Whether a part is there, or can be downloaded without asking the user. */
export async function isModelAtHand(
  voice: Voice,
  language: SpeechLanguage,
): Promise<boolean> {
  const model = voice.models[language];
  return (await isModelInstalled(model)) || !(await needsConsent(model));
}

/** Downloads everything the voice needs. */
export async function installVoice(voice: Voice): Promise<void> {
  for (const model of getVoiceModels(voice)) await getInstall(model).join();
}

export function cancelInstall(voice: Voice): void {
  for (const model of getVoiceModels(voice)) getInstall(model).cancel();
}

export async function deleteVoice(voice: Voice): Promise<void> {
  cancelInstall(voice);
  await unloadVoice();
  for (const model of getVoiceModels(voice)) {
    await deleteModel(model);
    setModelState(model, { isInstalled: false });
  }
}

export async function deleteAllVoices(): Promise<void> {
  VOICES.forEach(cancelInstall);
  await unloadVoice();
  await deleteAllModels();
  await refreshVoiceLibrary();
}

/** Looks in the phone's storage which voices are there. */
export async function refreshVoiceLibrary(): Promise<void> {
  const models = new Set(VOICES.flatMap(getVoiceModels));
  for (const model of models) {
    const { received, isUnpacking, error } =
      useVoiceLibrary.getState()[model.name] ?? {};
    if (received !== undefined || isUnpacking) continue;
    const isInstalled = await isModelInstalled(model);
    setModelState(
      model,
      isInstalled ? { isInstalled } : { isInstalled, error },
    );
  }
}
