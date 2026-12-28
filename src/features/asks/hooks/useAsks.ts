import { gmailKeys } from '@/src/features/gmail';
import { getAskRecords } from '@/src/shared/db/repositories/askRecords';
import { getRecentThreads } from '@/src/shared/db/repositories/threads';
import { useQuery } from '@tanstack/react-query';

const RECENT_DAYS = 14;
const MAX_THREADS = 200;
const INBOX = ['INBOX'];

/** Part of the inbox key, so that sync refreshes it. */
export const getAsksKey = (accountId: string) =>
  [...gmailKeys.threads(accountId, INBOX), 'asks'] as const;

/** Recent inbox threads with what is known about each of them. */
export function useAsks(accountId: string) {
  return useQuery({
    queryKey: getAsksKey(accountId),
    queryFn: () => {
      const since = new Date(Date.now() - RECENT_DAYS * 86_400_000);
      const threads = getRecentThreads(accountId, {
        labelIds: INBOX,
        since: since.toISOString(),
        limit: MAX_THREADS,
      });
      return { threads, records: getAskRecords(threads.map(({ id }) => id)) };
    },
    enabled: !!accountId,
  });
}
