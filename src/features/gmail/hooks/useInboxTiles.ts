import { useCallback, useMemo } from 'react';
import { useQuery } from '@tanstack/react-query';
import { getSenderReading } from '@/src/shared/db/repositories/stats/senderReading';
import type { EmailThread } from '@/src/shared/types';
import { packTiles } from '../services/tileLayout';
import { DEFAULT_TILE_SIZE, getTileSizes } from '../services/tileSize';

const THIRTY_MINUTES = 30 * 60 * 1000;

/** Arrange inbox threads into tiles sized by how much of a sender you read. */
export function useInboxTiles(
  accountId: string,
  threads: EmailThread[],
  { enabled, isComplete }: { enabled: boolean; isComplete: boolean },
) {
  const { data: sizes } = useQuery({
    // Shares the prefix that sync refreshes once new mail is in
    queryKey: ['contact-importance', accountId, 'tile-sizes'],
    queryFn: () => getTileSizes(getSenderReading(accountId)),
    enabled: enabled && !!accountId,
    staleTime: THIRTY_MINUTES,
  });

  const sizeOf = useCallback(
    (thread: EmailThread) =>
      sizes?.get(thread.participants[0]?.email.toLowerCase() ?? '') ??
      DEFAULT_TILE_SIZE,
    [sizes],
  );

  const rows = useMemo(
    () => (enabled ? packTiles(threads, sizeOf, { isComplete }) : []),
    [enabled, threads, sizeOf, isComplete],
  );

  return { rows, sizeOf };
}
