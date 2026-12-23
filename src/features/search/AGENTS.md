# AGENTS.md — Search Feature

<!-- Scope: Rules for features/search/ — hybrid search, Gmail API search, BM25 reranking.
     Convention: Dev.to Feature-Based → features/search/ with components/ + services/. -->

## Domain

`features/search/` owns hybrid email search combining local FTS5 index with Gmail API search and BM25 reranking. It does **not** handle direct Gmail mutations, AI inference, or TTS.

## Cross-Feature Dependencies

| Direction          | What                                                                        | Via                 |
| ------------------ | --------------------------------------------------------------------------- | ------------------- |
| `gmail` → `search` | `searchLocalMail`, `mergeResults`, `rankWithAi`, `GenerateFn`, search types | `@/features/search` |

The `useSearchThreads` hook in gmail combines both sources: local results first, then Gmail's, then the AI order.

## Structure

```
features/search/
├── services/localSearch.ts   # FTS5 search with quick filters, a few milliseconds
├── services/mergeResults.ts  # Local results first, Gmail results appended
├── services/aiRanking.ts     # Final order from AI, text match and sender importance
├── services/reranker.ts      # AI relevance scores
├── types.ts            # SearchParams, SearchResult, QuickFilters, FTSMatch
└── index.ts            # Public barrel
```

## Architecture

1. **FTS5 index** (`db/repositories/search/`) — Local SQLite full-text search
2. **Gmail API search** — `searchViaGmailApi` in `features/gmail` covers archived mail and message bodies; it downloads only threads that are not saved yet
3. **Merge** (`mergeResults.ts`) — Combines local + remote, deduplicates, never moves visible results
4. **Ranking** (`aiRanking.ts`) — Runs in the background and must not block results

## Components (currently in `components/search/`)

Legacy — migrate on touch to `features/search/components/`:

| Current location     | Files                                                                                                                                       |
| -------------------- | ------------------------------------------------------------------------------------------------------------------------------------------- |
| `components/search/` | `FilterChip.tsx`, `SearchFilters.tsx`, `SearchInput.tsx`, `SearchModal.tsx`, `SearchResults.tsx`, `filterHelpers.ts`, `useSearchFilters.ts` |

## Rules

- Search never modifies Gmail data — it only reads
- Saving a thread updates its FTS entry; search only rebuilds an empty index
- `searchViaGmailApi` goes through the centralized rate limiter (handled in gmail feature)
- Never import AI or TTS modules from this feature directly
- Reranking receives a `GenerateFn` injection (Dependency Inversion) — no direct AI provider import
