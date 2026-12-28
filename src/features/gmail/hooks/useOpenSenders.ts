import { useCallback, useState } from 'react';

const PAGE_SIZE = 50;
const NONE: ReadonlyMap<string, number> = new Map();

/** Which senders are open in a folder, and how many threads each one shows. */
export function useOpenSenders(folder: string) {
  const [state, setState] = useState({ folder, limits: NONE });
  // Another folder starts with every sender closed
  const limits = state.folder === folder ? state.limits : NONE;

  const update = useCallback(
    (change: (limits: Map<string, number>) => void) =>
      setState((prev) => {
        const next = new Map(prev.folder === folder ? prev.limits : NONE);
        change(next);
        return { folder, limits: next };
      }),
    [folder],
  );

  const toggle = useCallback(
    (email: string) =>
      update((next) => {
        if (!next.delete(email)) next.set(email, PAGE_SIZE);
      }),
    [update],
  );

  const showMore = useCallback(
    (email: string) =>
      update((next) => next.set(email, (next.get(email) ?? 0) + PAGE_SIZE)),
    [update],
  );

  return { limits, toggle, showMore };
}
