import { useMemo } from 'react';
import { useQuery } from '@tanstack/react-query';
import {
  mergeResults,
  rankWithAi,
  searchLocalMail,
  type GenerateFn,
  type SearchParams,
} from '@/src/features/search';
import { gmailKeys } from '../services/queryKeys';
import { searchContacts } from '../services/contacts';
import { searchViaGmailApi } from '../services/searchApi';

const ONE_MINUTE = 60 * 1000;
const TWENTY_FOUR_HOURS = 24 * 60 * 60 * 1000;

/**
 * Search the whole mailbox. Saved mail shows at once, Gmail then adds what is
 * not saved, and AI reorders the complete list in the background.
 */
export const useSearchThreads = (
  accountId: string,
  params: SearchParams,
  generateFn?: GenerateFn,
) => {
  const { query, filters, importanceMap } = params;
  const enabled = !!accountId && query.length >= 3;
  const keyFor = (source: string, ids?: string[]) =>
    gmailKeys.search(accountId, query, { ...filters, source, ids });

  const local = useQuery({
    queryKey: keyFor('local'),
    queryFn: () => searchLocalMail(accountId, params),
    enabled,
    staleTime: 0,
  });

  const remote = useQuery({
    queryKey: keyFor('gmail'),
    queryFn: () => searchViaGmailApi(accountId, query, filters),
    enabled,
    staleTime: ONE_MINUTE,
    retry: false, // the Gmail client already retries
  });

  const merged = useMemo(
    () => mergeResults(local.data, remote.data),
    [local.data, remote.data],
  );

  const ranked = useQuery({
    queryKey: keyFor(
      'ranked',
      merged.map((r) => r.thread.id),
    ),
    queryFn: () => rankWithAi(query, merged, generateFn!, importanceMap),
    enabled: enabled && !!generateFn && !remote.isFetching && merged.length > 1,
  });

  return {
    results: ranked.data ?? merged,
    isSearchingGmail: enabled && remote.isFetching,
    isGmailUnavailable: remote.isError,
  };
};

export const useSearchContacts = (query: string) =>
  useQuery({
    queryKey: gmailKeys.contacts(query),
    queryFn: () => searchContacts(query),
    enabled: query.length >= 2,
    staleTime: TWENTY_FOUR_HOURS,
  });
