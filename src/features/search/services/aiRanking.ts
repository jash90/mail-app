import type { SearchResult } from '../types';
import { rerankCandidates, type GenerateFn } from './reranker';

/** The AI reads a limited list, so both sources get a share of it. */
const AI_CANDIDATES = 15;
const AI_CANDIDATES_FROM_GMAIL = 5;

function pickCandidates(results: SearchResult[]): SearchResult[] {
  const local = results.filter((r) => r.ftsScore !== 0);
  const remote = results.filter((r) => r.ftsScore === 0);
  const remoteCount = Math.max(
    AI_CANDIDATES_FROM_GMAIL,
    AI_CANDIDATES - local.length,
  );
  const picked = remote.slice(0, remoteCount);
  return [...local.slice(0, AI_CANDIDATES - picked.length), ...picked];
}

/** For results without a score, e.g. those found only by Gmail. */
const NEUTRAL_SCORE = 0.5;

/** Order results by AI relevance, text match and how important the sender is. */
export async function rankWithAi(
  query: string,
  results: SearchResult[],
  generate: GenerateFn,
  importanceMap?: Map<string, number>,
): Promise<SearchResult[]> {
  const aiScores = await rerankCandidates(
    query,
    pickCandidates(results),
    generate,
    importanceMap,
  );

  const ranks = results.map((r) => r.ftsScore).filter((rank) => rank !== 0);
  const best = Math.min(...ranks); // BM25: a lower rank is more relevant
  const worst = Math.max(...ranks);
  const textScore = (rank: number) =>
    rank === 0 || best === worst
      ? NEUTRAL_SCORE
      : (worst - rank) / (worst - best);

  return results
    .map((result) => {
      const sender = result.thread.participants[0]?.email.toLowerCase() ?? '';
      const contactImportance = importanceMap?.get(sender) ?? 1;
      const aiScore = aiScores.get(result.thread.id) ?? NEUTRAL_SCORE * 10;
      return {
        ...result,
        aiScore,
        contactImportance,
        finalScore:
          0.3 * textScore(result.ftsScore) +
          0.5 * (aiScore / 10) +
          0.2 * (contactImportance / 5),
      };
    })
    .sort((a, b) => b.finalScore - a.finalScore);
}

/** Put results in the given order. The results themselves stay up to date. */
export function applyOrder(
  results: SearchResult[],
  order: string[] | undefined,
): SearchResult[] {
  if (!order) return results;
  const place = new Map(order.map((id, i) => [id, i]));
  return [...results].sort(
    (a, b) =>
      (place.get(a.thread.id) ?? Infinity) -
      (place.get(b.thread.id) ?? Infinity),
  );
}

/**
 * Keep results where they are until the user chooses the given order, so none
 * moves away from under a finger. Results that arrive after that go to the end.
 */
export function orderOnRequest(
  results: SearchResult[],
  order: string[] | undefined,
  chosenOrder: string[] | undefined,
): { results: SearchResult[]; canSort: boolean } {
  const shown = applyOrder(results, chosenOrder);
  const best = order ? applyOrder(results, order) : shown;
  return { results: shown, canSort: best.some((r, i) => r !== shown[i]) };
}
