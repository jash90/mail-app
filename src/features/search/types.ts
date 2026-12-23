import type { EmailThread } from '@/src/shared/types';
import type { QuickFilters, SearchResult } from '@/src/shared/types/search';

export type { QuickFilters, SearchResult } from '@/src/shared/types/search';

/** Full search parameters */
export interface SearchParams {
  query: string;
  filters: QuickFilters;
  importanceMap?: Map<string, number>;
}

/** Internal FTS match row */
export interface FTSMatch {
  threadId: string;
  rank: number;
}
