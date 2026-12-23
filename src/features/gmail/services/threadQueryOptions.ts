import { getThreadsByProviderIds } from '@/src/shared/db/repositories/threads';
import { getThread } from '../threads';
import { getSavedThreadMessages, getThreadMessages } from './messages';
import { gmailKeys } from './queryKeys';

/** A saved thread is kept up to date by sync, so Gmail is only a fallback. */
export const threadQueryOptions = (accountId: string, threadId: string) => ({
  queryKey: gmailKeys.thread(accountId, threadId),
  queryFn: async () =>
    getThreadsByProviderIds(accountId, [threadId])[0] ??
    (await getThread(accountId, threadId)),
});

/** Saved messages show at once and are refreshed from Gmail in the background. */
export const threadMessagesQueryOptions = (
  accountId: string,
  threadId: string,
) => ({
  queryKey: gmailKeys.messages(accountId, threadId),
  queryFn: () => getThreadMessages(accountId, threadId),
  initialData: () => getSavedThreadMessages(accountId, threadId),
  initialDataUpdatedAt: 0, // always outdated, so opening a thread refreshes it
});
