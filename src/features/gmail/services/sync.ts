import type { SyncState, SyncResult } from '@/src/shared/types';
import type { GmailHistoryEvent } from '../types';
import { gmailRequest } from './api';
import { getLabels } from './labels';
import { listThreads, batchGetThreads } from '../threads';
import {
  getSyncState,
  upsertSyncState,
} from '@/src/shared/db/repositories/syncState';
import { SyncError } from '@/src/shared/services/errors';
import { NonRetryableError } from '@/src/shared/services/rateLimiter';

/** How often to ask for a page while Gmail refuses some of its threads. */
const PAGE_ATTEMPTS = 3;

/** List a page, repeating it a few times until all of its threads arrive. */
const listInboxPage = async (
  accountId: string,
  options?: Parameters<typeof listThreads>[2],
) => {
  let page = await listThreads(accountId, ['INBOX'], options);
  const threads = [...page.threads];
  for (let i = 1; i < PAGE_ATTEMPTS && !page.isComplete; i++) {
    page = await listThreads(accountId, ['INBOX'], options);
    threads.push(...page.threads);
  }
  return { threads, nextPageToken: page.nextPageToken };
};

const handleSyncError = (
  result: SyncResult,
  error: unknown,
  fallbackMessage: string,
  code: ConstructorParameters<typeof SyncError>[0] = 'API_ERROR',
): SyncResult => {
  const syncErr =
    error instanceof SyncError
      ? error
      : new SyncError(
          code,
          error instanceof Error ? error.message : fallbackMessage,
          error,
        );
  result.success = false;
  result.errors.push(syncErr.message);
  result.new_sync_state.status = 'error';
  result.new_sync_state.error_message = syncErr.message;
  return result;
};

/** Gmail keeps about a week of history and answers 404 for anything older. */
const isHistoryExpired = (error: unknown) =>
  error instanceof NonRetryableError && error.status === 404;

/** Read all changes since the given point, following every result page. */
const fetchHistory = async (
  startHistoryId: string,
): Promise<{ history: GmailHistoryEvent[]; historyId: string }> => {
  const history: GmailHistoryEvent[] = [];
  let pageToken: string | undefined;
  let historyId = startHistoryId;

  do {
    const params = new URLSearchParams({
      startHistoryId,
      ...(pageToken && { pageToken }),
    });
    const page = await gmailRequest<{
      history?: GmailHistoryEvent[];
      historyId: string;
      nextPageToken?: string;
    }>(`/history?${params}`);

    history.push(...(page.history ?? []));
    historyId = page.historyId;
    pageToken = page.nextPageToken;
  } while (pageToken);

  return { history, historyId };
};

export const performIncrementalSync = async (
  accountId: string,
  syncState: SyncState,
): Promise<SyncResult> => {
  const result: SyncResult = {
    success: true,
    synced_threads: 0,
    synced_messages: 0,
    errors: [],
    new_sync_state: { ...syncState, status: 'idle' },
  };

  try {
    if (!syncState.history_id) {
      return performFullSync(accountId);
    }

    const { history, historyId } = await fetchHistory(syncState.history_id);
    let isComplete = true;

    if (history.length > 0) {
      const changedThreadIds = new Set<string>();

      for (const event of history) {
        event.messagesAdded?.forEach((m) => {
          changedThreadIds.add(m.message.threadId);
          result.synced_messages++;
        });
        event.messagesDeleted?.forEach((m) =>
          changedThreadIds.add(m.message.threadId),
        );
        event.labelsAdded?.forEach((m) =>
          changedThreadIds.add(m.message.threadId),
        );
        event.labelsRemoved?.forEach((m) =>
          changedThreadIds.add(m.message.threadId),
        );
      }

      if (changedThreadIds.size > 0) {
        const { threads, unresolvedIds } = await batchGetThreads(accountId, [
          ...changedThreadIds,
        ]);
        result.synced_threads = threads.length;
        isComplete = unresolvedIds.length === 0;
      }
    }

    // Moving the cursor past unavailable threads would skip their changes.
    if (isComplete) result.new_sync_state.history_id = historyId;
    result.new_sync_state.last_synced_at = new Date().toISOString();

    return result;
  } catch (error) {
    if (isHistoryExpired(error)) {
      const caughtUp = await performFullSync(accountId, {
        refreshSince: syncState.last_synced_at,
      });
      if (caughtUp.success) return caughtUp;

      // Keep the old cursor, so the next sync catches up from the same point.
      const { status, error_message } = caughtUp.new_sync_state;
      return {
        ...caughtUp,
        new_sync_state: { ...syncState, status, error_message },
      };
    }

    return handleSyncError(result, error, 'Sync failed', 'API_ERROR');
  }
};

/**
 * Sync without a history cursor. After a long absence, pass `refreshSince` to
 * also refresh known threads: a new reply moves its thread to the top, so it is
 * enough to go back to the last sync.
 */
export const performFullSync = async (
  accountId: string,
  { refreshSince }: { refreshSince?: string } = {},
): Promise<SyncResult> => {
  const result: SyncResult = {
    success: true,
    synced_threads: 0,
    synced_messages: 0,
    errors: [],
    new_sync_state: {
      status: 'idle',
      last_synced_at: new Date().toISOString(),
    },
  };

  try {
    try {
      await getLabels(accountId);
    } catch {
      /* non-blocking */
    }

    // Taken before listing, so changes made in the meantime are not missed.
    const profile = await gmailRequest<{ historyId: string }>('/profile');

    if (refreshSince) {
      let cursor: string | undefined;
      let reachedLastSync = false;
      do {
        const page = await listInboxPage(accountId, {
          cursor,
          refreshKnown: true,
        });
        result.synced_threads += page.threads.length;
        cursor = page.nextPageToken;
        reachedLastSync = page.threads.some(
          (thread) => thread.last_message_at < refreshSince,
        );
      } while (cursor && !reachedLastSync);

      result.new_sync_state.next_page_token = cursor;
      result.new_sync_state.history_id = profile.historyId;
      return result;
    }

    const page = await listInboxPage(accountId);
    result.synced_threads = page.threads.length;
    result.new_sync_state.next_page_token = page.nextPageToken;
    result.new_sync_state.history_id = profile.historyId;
    return result;
  } catch (error) {
    return handleSyncError(result, error, 'Full sync failed');
  }
};

/** Fetch threads for a specific label from Gmail API and store in SQLite. */
export const syncLabelThreads = async (
  accountId: string,
  labelIds: string[],
): Promise<SyncResult> => {
  const result: SyncResult = {
    success: true,
    synced_threads: 0,
    synced_messages: 0,
    errors: [],
    new_sync_state: {
      status: 'idle',
      last_synced_at: new Date().toISOString(),
    },
  };

  try {
    const { threads } = await listThreads(accountId, labelIds);
    result.synced_threads = threads.length;
    return result;
  } catch (error) {
    return handleSyncError(
      result,
      error,
      `Sync for labels ${labelIds.join(',')} failed`,
    );
  }
};

/**
 * Fetch the next page of threads from Gmail API using the saved nextPageToken.
 * An incomplete page is reported as failed and keeps its token, so it can be
 * repeated. Pass `acceptPartial` to move on regardless.
 */
export const syncNextPage = async (
  accountId: string,
  { acceptPartial = false }: { acceptPartial?: boolean } = {},
): Promise<SyncResult> => {
  const state = getSyncState(accountId);
  const result: SyncResult = {
    success: true,
    synced_threads: 0,
    synced_messages: 0,
    errors: [],
    new_sync_state: {
      status: 'idle',
      history_id: state?.history_id,
      last_synced_at: state?.last_synced_at,
      next_page_token: state?.next_page_token,
    },
  };

  if (!state?.next_page_token) {
    return result;
  }

  try {
    const { threads, nextPageToken, isComplete } = await listThreads(
      accountId,
      ['INBOX'],
      { cursor: state.next_page_token },
    );
    result.synced_threads = threads.length;

    if (!isComplete && !acceptPartial) {
      throw new SyncError('RATE_LIMITED', 'Some threads are unavailable');
    }

    result.new_sync_state.next_page_token = nextPageToken;
    return result;
  } catch (error) {
    return handleSyncError(result, error, 'Next page sync failed');
  }
};
