import type { SearchResult } from '../types';

/**
 * Combine saved mail with results from Gmail. Local results come first and keep
 * their place, so the list does not jump when Gmail answers.
 */
export function mergeResults(
  local: SearchResult[] = [],
  remote: SearchResult[] = [],
): SearchResult[] {
  const seen = new Set(local.map((r) => r.thread.id));
  return [...local, ...remote.filter((r) => !seen.has(r.thread.id))];
}
