import { useCallback, useEffect, useState } from 'react';

const VISIBLE_MS = 7000;

export interface UndoNotice {
  message: string;
  undo?: () => void;
  /** Stays until something else is shown, for work that goes on. */
  isLasting?: boolean;
  /** The next step the user may want, such as the rest from one sender. */
  more?: { label: string; onPress: () => void };
}

/** The message about the last change, shown for a few seconds. */
export function useUndoNotice() {
  const [notice, setNotice] = useState<UndoNotice | null>(null);

  useEffect(() => {
    if (!notice || notice.isLasting) return;
    const timeout = setTimeout(() => setNotice(null), VISIBLE_MS);
    return () => clearTimeout(timeout);
  }, [notice]);

  const undo = useCallback(() => {
    notice?.undo?.();
    setNotice(null);
  }, [notice]);

  return { notice, show: setNotice, undo };
}
