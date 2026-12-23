import { gmailRequest } from './api';
import { batchGetThreads } from '../threads';
import { getLabels } from '@/src/shared/db/repositories/labels';
import { getThreadsByProviderIds } from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';
import type { QuickFilters, SearchResult } from '@/src/shared/types/search';

const MAX_RESULTS = 20;

/**
 * Convert QuickFilters to Gmail `q` operators.
 * @see https://support.google.com/mail/answer/7190
 */
function buildGmailQuery(
  textQuery: string,
  filters: QuickFilters,
  accountId: string,
): string {
  const parts: string[] = [textQuery];

  if (filters.isUnread) parts.push('is:unread');
  if (filters.isStarred) parts.push('is:starred');
  if (filters.isNewsletter) parts.push('category:promotions');
  // isAutoReply has no Gmail q equivalent — filtered after the search

  if (filters.timeRange && filters.timeRange !== 'all') {
    const timeMap = { week: '7d', month: '1m', year: '1y' } as const;
    parts.push(`newer_than:${timeMap[filters.timeRange]}`);
  }

  if (filters.labelIds?.length) {
    // Gmail q uses label names, not IDs — resolve from local DB
    const allLabels = getLabels(accountId);
    const labelMap = new Map(allLabels.map((l) => [l.id, l.name]));
    for (const id of filters.labelIds) {
      const name = labelMap.get(id);
      if (name) {
        parts.push(name.includes(' ') ? `label:"${name}"` : `label:${name}`);
      }
    }
  }

  return parts.join(' ');
}

export interface GmailSearchResult {
  results: SearchResult[];
  /** False when Gmail refused some of the found threads. */
  isComplete: boolean;
}

/**
 * Search the whole mailbox on Gmail's side, including archived mail and message
 * bodies. Only threads that are not saved yet are downloaded.
 */
export async function searchViaGmailApi(
  accountId: string,
  query: string,
  filters: QuickFilters = {},
): Promise<GmailSearchResult> {
  if (!query || query.trim().length < 3) {
    return { results: [], isComplete: true };
  }

  const params = new URLSearchParams({
    q: buildGmailQuery(query, filters, accountId),
    maxResults: String(MAX_RESULTS),
  });
  const response = await gmailRequest<{ threads?: { id: string }[] }>(
    `/threads?${params}`,
  );
  const ids = response.threads?.map((t) => t.id) ?? [];
  if (ids.length === 0) return { results: [], isComplete: true };

  const byId = new Map(
    getThreadsByProviderIds(accountId, ids).map((t) => [
      t.provider_thread_id,
      t,
    ]),
  );
  const missingIds = ids.filter((id) => !byId.has(id));
  let isComplete = true;
  if (missingIds.length > 0) {
    const batch = await batchGetThreads(accountId, missingIds);
    batch.threads.forEach((t) => byId.set(t.provider_thread_id, t));
    isComplete = batch.unresolvedIds.length === 0;
  }

  const results = ids
    .map((id) => byId.get(id))
    .filter((t): t is EmailThread => !!t)
    .filter((t) => !filters.isAutoReply || t.is_auto_reply)
    .map((thread) => ({ thread, ftsScore: 0, finalScore: 0 }));
  return { results, isComplete };
}
