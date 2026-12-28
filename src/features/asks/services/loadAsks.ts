import {
  getAskRecords,
  getOpenAskThreadIds,
} from '@/src/shared/db/repositories/askRecords';
import {
  getRecentThreads,
  getThreadsByIds,
} from '@/src/shared/db/repositories/threads';

const RECENT_DAYS = 14;
const MAX_THREADS = 200;
const INBOX = ['INBOX'];

/**
 * Inbox threads with what is known about each of them: the recent ones, which
 * the AI reads, and older ones with a task that is still open.
 */
export function loadAsks(accountId: string, now: Date) {
  const since = new Date(now.getTime() - RECENT_DAYS * 86_400_000);
  const recent = getRecentThreads(accountId, {
    labelIds: INBOX,
    since: since.toISOString(),
    limit: MAX_THREADS,
  });
  const recentIds = new Set(recent.map(({ id }) => id));
  const olderIds = getOpenAskThreadIds().filter((id) => !recentIds.has(id));
  const older = getThreadsByIds(accountId, olderIds, INBOX);
  const threads = [...recent, ...older];
  return { threads, records: getAskRecords(threads.map(({ id }) => id)) };
}
