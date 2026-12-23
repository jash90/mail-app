import { create } from 'zustand';
import { persist, createJSONStorage } from 'zustand/middleware';
import { secureStorage } from './secureStorage';

export type InboxLayout = 'tiles' | 'list';

interface InboxLayoutState {
  layout: InboxLayout;
  toggleLayout: () => void;
}

export const useInboxLayoutStore = create<InboxLayoutState>()(
  persist(
    (set) => ({
      layout: 'tiles',
      toggleLayout: () =>
        set(({ layout }) => ({
          layout: layout === 'tiles' ? 'list' : 'tiles',
        })),
    }),
    {
      name: 'inbox-layout-store',
      storage: createJSONStorage(() => secureStorage),
    },
  ),
);
