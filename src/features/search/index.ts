export { searchLocalMail } from './services/localSearch';
export { mergeResults } from './services/mergeResults';
export { rankWithAi } from './services/aiRanking';
export { rerankCandidates, type GenerateFn } from './services/reranker';
export type {
  SearchParams,
  SearchResult,
  QuickFilters,
  FTSMatch,
} from './types';
