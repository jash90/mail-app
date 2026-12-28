import { useVoiceStore } from '@/src/shared/store/voiceStore';
import { useVoiceLibrary } from '../services/voiceLibrary';
import { getVoiceStatus } from '../services/voiceStatus';
import { resolveVoice } from '../services/voices';

/** How far the download of the chosen voice is, or null without one. */
export function useInstallLabel(): string | null {
  const voice = resolveVoice(useVoiceStore((s) => s.voiceId));
  const library = useVoiceLibrary();
  const { isInstalling, label } = getVoiceStatus(library, voice);
  return isInstalling ? label : null;
}
