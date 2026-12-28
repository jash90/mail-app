import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { secureStorage } from './secureStorage';

interface VoiceState {
  /** Null until the user chooses, so that the default may change. */
  voiceId: string | null;
  setVoiceId: (id: string) => void;
}

export const useVoiceStore = create<VoiceState>()(
  persist(
    (set) => ({
      voiceId: null,
      setVoiceId: (voiceId) => set({ voiceId }),
    }),
    {
      name: 'voice-store',
      storage: createJSONStorage(() => secureStorage),
    },
  ),
);
