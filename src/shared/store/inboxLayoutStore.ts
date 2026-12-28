import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { secureStorage } from './secureStorage';

export type InboxLayout = 'asks' | 'tiles' | 'list' | 'senders';

interface InboxLayoutState {
  layout: InboxLayout;
  setLayout: (layout: InboxLayout) => void;
}

export const useInboxLayoutStore = create<InboxLayoutState>()(
  persist(
    (set) => ({
      layout: 'tiles',
      setLayout: (layout) => set({ layout }),
    }),
    {
      name: 'inbox-layout-store',
      storage: createJSONStorage(() => secureStorage),
    },
  ),
);
