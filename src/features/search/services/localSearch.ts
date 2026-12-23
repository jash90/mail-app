import {
  searchFTS,
  isFTSIndexEmpty,
  rebuildFTSIndex,
} from '@/src/shared/db/repositories/search';
import { searchThreadsWithFilters } from '@/src/shared/db/repositories/threads';
import type { SearchParams, SearchResult } from '../types';

const FTS_CANDIDATE_LIMIT = 50;
const RESULT_LIMIT = 20;

/** Search saved mail. Takes a few milliseconds, so results show immediately. */
export function searchLocalMail(
  accountId: string,
  { query, filters, importanceMap }: SearchParams,
): SearchResult[] {
  // Safety net: saving threads keeps the index up to date
  if (isFTSIndexEmpty()) rebuildFTSIndex();

  const matches = searchFTS(query, FTS_CANDIDATE_LIMIT);
  if (matches.length === 0) return [];

  const ranks = new Map(matches.map((m) => [m.threadId, m.rank]));

  // The repository keeps the order of the matches, most relevant first
  return searchThreadsWithFilters(
    accountId,
    matches.map((m) => m.threadId),
    filters,
  )
    .slice(0, RESULT_LIMIT)
    .map((thread) => {
      const ftsScore = ranks.get(thread.id) ?? 0;
      const sender = thread.participants[0]?.email.toLowerCase() ?? '';
      return {
        thread,
        ftsScore,
        contactImportance: importanceMap?.get(sender) ?? 1,
        finalScore: -ftsScore, // BM25: a lower rank is more relevant
      };
    });
}
