import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { secureStorage } from './secureStorage';

interface AiSettingsState {
  aiProvider: 'cloud' | 'local';
  localModelId: string;
  /** Null until the user chooses, so that the default may change. */
  cloudModelId: string | null;
  setAiProvider: (provider: 'cloud' | 'local') => void;
  setLocalModelId: (id: string) => void;
  setCloudModelId: (id: string) => void;
}

export const useAiSettingsStore = create<AiSettingsState>()(
  persist(
    (set) => ({
      aiProvider: 'cloud',
      localModelId: 'llama3.2-3b',
      cloudModelId: null,
      setAiProvider: (aiProvider) => set({ aiProvider }),
      setLocalModelId: (localModelId) => set({ localModelId }),
      setCloudModelId: (cloudModelId) => set({ cloudModelId }),
    }),
    {
      name: 'ai-settings-store',
      storage: createJSONStorage(() => secureStorage),
    },
  ),
);
