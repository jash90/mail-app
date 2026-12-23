import type { EmailThread, CursorPagination } from '@/src/shared/types';
import type { GmailThread } from '../types';
import { GMAIL_API, RATE_LIMIT } from '@/src/shared/config/constants';
import { chunk } from '@/src/shared/services/chunk';
import { delay } from '@/src/shared/services/rateLimiter';
import { apiRequestRaw, gmailRequest } from '../services/api';
import { parseMultipartResponseWithStatus } from '../helpers';
import {
  upsertThreads,
  countExistingThreads,
  filterNewProviderThreadIds,
  deleteThread as deleteThreadDb,
} from '@/src/shared/db/repositories/threads';
import { mapGmailThreadToEmailThread } from './transform';

const THREAD_METADATA_PARAMS =
  'format=metadata&metadataHeaders=Subject&metadataHeaders=From&metadataHeaders=To&metadataHeaders=Date&metadataHeaders=List-Id&metadataHeaders=List-Unsubscribe&metadataHeaders=Auto-Submitted';

/** Gmail runs the parts of a batch in parallel, so large batches hit its limit. */
const BATCH_SIZE = 25;
const MAX_PART_RETRIES = 3;

const isGone = (status: number) => status === 404 || status === 410;
const isTemporary = (status: number) =>
  status === 429 || status === 403 || status >= 500;

/** Fetch and save one batch. Returns the threads and the IDs worth retrying. */
const fetchThreadBatch = async (
  accountId: string,
  threadIds: string[],
): Promise<{ threads: EmailThread[]; retryIds: string[] }> => {
  const boundary = `batch_${Date.now()}`;

  const body =
    threadIds
      .map(
        (id) =>
          `--${boundary}\r\nContent-Type: application/http\r\nContent-ID: <${id}>\r\n\r\n` +
          `GET /gmail/v1/users/me/threads/${id}?${THREAD_METADATA_PARAMS} HTTP/1.1\r\n\r\n`,
      )
      .join('') + `--${boundary}--`;

  const response = await apiRequestRaw(GMAIL_API.batchUrl, {
    method: 'POST',
    headers: {
      'Content-Type': `multipart/mixed; boundary=${boundary}`,
    },
    body,
  });

  const responseText = await response.text();
  const responseBoundary =
    response.headers.get('content-type')?.match(/boundary=(.+)/)?.[1] ??
    boundary;

  const allParts = parseMultipartResponseWithStatus(
    responseText,
    responseBoundary,
  );

  const successThreads: GmailThread[] = [];
  const retryIds: string[] = [];
  for (const part of allParts) {
    if (part.status >= 200 && part.status < 300 && part.body) {
      successThreads.push(part.body as GmailThread);
    } else if (!part.contentId) {
      continue;
    } else if (isGone(part.status)) {
      try {
        deleteThreadDb(`${accountId}_${part.contentId}`);
      } catch (e) {
        console.error('[batchGetThreads] Failed to delete thread:', e);
      }
    } else if (isTemporary(part.status)) {
      retryIds.push(part.contentId);
    } else {
      console.warn(
        `[Gmail] Failed to fetch thread ${part.contentId}: HTTP ${part.status}`,
      );
    }
  }

  const threads = successThreads
    .map((thread) => mapGmailThreadToEmailThread(accountId, thread))
    .filter((t): t is EmailThread => t !== null);

  // Persist to SQLite
  try {
    upsertThreads(threads);
  } catch (e) {
    console.error('[batchGetThreads] DB upsert failed:', e);
  }

  return { threads, retryIds };
};

export interface ThreadBatchResult {
  threads: EmailThread[];
  /** Threads Gmail still refused after all retries. */
  unresolvedIds: string[];
}

/**
 * Fetch multiple threads through the Gmail Batch API.
 * Threads that fail temporarily are retried and never removed locally.
 */
export const batchGetThreads = async (
  accountId: string,
  threadIds: string[],
): Promise<ThreadBatchResult> => {
  let pending = threadIds;
  const fetched: EmailThread[] = [];

  for (let attempt = 0; attempt <= MAX_PART_RETRIES; attempt++) {
    if (pending.length === 0) break;
    if (attempt > 0) await delay(RATE_LIMIT.baseDelayMs * 2 ** (attempt - 1));

    const retryIds: string[] = [];
    for (const ids of chunk(pending, BATCH_SIZE)) {
      const batch = await fetchThreadBatch(accountId, ids);
      fetched.push(...batch.threads);
      retryIds.push(...batch.retryIds);
    }
    pending = retryIds;
  }

  if (pending.length > 0) {
    console.warn(
      `[Gmail] ${pending.length} threads still unavailable after ${MAX_PART_RETRIES} retries, keeping local copies`,
    );
  }
  return { threads: fetched, unresolvedIds: pending };
};

export const listThreads = async (
  accountId: string,
  labelIds: string[] = ['INBOX'],
  {
    cursor,
    limit = 50,
    refreshKnown = false,
  }: CursorPagination & {
    /** Also fetch threads that already exist locally. */
    refreshKnown?: boolean;
  } = {},
): Promise<{
  threads: EmailThread[];
  nextPageToken?: string;
  /** False when Gmail refused some threads of this page. */
  isComplete: boolean;
}> => {
  const params = new URLSearchParams({
    maxResults: String(limit),
    ...(cursor && { pageToken: cursor }),
  });
  for (const id of labelIds) {
    params.append('labelIds', id);
  }

  const response = await gmailRequest<{
    threads?: Array<{ id: string; snippet: string; historyId: string }>;
    nextPageToken?: string;
  }>(`/threads?${params}`);

  if (!response.threads) {
    return { threads: [], nextPageToken: undefined, isComplete: true };
  }

  const allThreadIds = response.threads.map((t) => t.id);

  // Fast path: single COUNT(*) — if all threads exist locally, skip batch entirely
  if (
    !refreshKnown &&
    countExistingThreads(accountId, allThreadIds) === allThreadIds.length
  ) {
    return {
      threads: [],
      nextPageToken: response.nextPageToken,
      isComplete: true,
    };
  }

  const idsToFetch = refreshKnown
    ? allThreadIds
    : filterNewProviderThreadIds(accountId, allThreadIds);
  const { threads, unresolvedIds } = await batchGetThreads(
    accountId,
    idsToFetch,
  );

  return {
    threads,
    nextPageToken: response.nextPageToken,
    isComplete: unresolvedIds.length === 0,
  };
};

export const getThread = async (
  accountId: string,
  threadId: string,
): Promise<EmailThread | null> => {
  try {
    const thread = await gmailRequest<GmailThread>(
      `/threads/${threadId}?${THREAD_METADATA_PARAMS}`,
    );
    const mapped = mapGmailThreadToEmailThread(accountId, thread);
    if (mapped) {
      try {
        upsertThreads([mapped]);
      } catch (e) {
        console.error('[getThread] DB upsert failed:', e);
      }
    }
    return mapped;
  } catch (error) {
    console.error(`Failed to get thread ${threadId}`, { error });
    return null;
  }
};
