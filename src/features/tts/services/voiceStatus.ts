import type { VoiceLibrary } from './voiceLibrary';
import { getVoiceModels, toMegabytes, type Voice } from './voices';

export interface VoiceStatus {
  /** Reads Polish already. A part for another language may be missing. */
  isUsable: boolean;
  isComplete: boolean;
  isInstalling: boolean;
  /** For the user, empty until the phone's storage was checked. */
  label: string;
  hasFailed: boolean;
}

function describeProgress(received: number, total: number): string {
  const percent = Math.floor((received / total) * 100);
  return `Downloading ${percent}%, ${toMegabytes(received)} of ${toMegabytes(total)} MB`;
}

/** Sums up the models of a voice for the user. */
export function getVoiceStatus(
  library: VoiceLibrary,
  voice: Voice,
): VoiceStatus {
  const models = getVoiceModels(voice).map((model) => ({
    size: model.downloadSize,
    state: library[model.name] ?? {},
  }));
  const active = models.find(({ state }) => state.received !== undefined);
  const isUnpacking = models.some(({ state }) => state.isUnpacking);
  const error = models.find(({ state }) => state.error)?.state.error;
  const missing = models.filter(({ state }) => state.isInstalled === false);
  const missingSize = missing.reduce((sum, { size }) => sum + size, 0);
  const totalSize = models.reduce((sum, { size }) => sum + size, 0);
  const isComplete = models.every(({ state }) => state.isInstalled);

  let label = '';
  if (active) label = describeProgress(active.state.received!, active.size);
  else if (isUnpacking) label = 'Unpacking…';
  else if (error) label = error;
  else if (isComplete) label = `Downloaded, ${toMegabytes(totalSize)} MB`;
  else if (missing.length === models.length)
    label = `Not downloaded, ${toMegabytes(totalSize)} MB`;
  else if (missing.length)
    label = `Partly downloaded, ${toMegabytes(missingSize)} MB missing`;

  return {
    isUsable: library[voice.models.pl.name]?.isInstalled === true,
    isComplete,
    isInstalling: active !== undefined || isUnpacking,
    label,
    hasFailed: !active && !isUnpacking && error !== undefined,
  };
}
