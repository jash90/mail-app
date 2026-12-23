import { useMemo, useState } from 'react';
import { useQuery } from '@tanstack/react-query';
import {
  mergeResults,
  orderOnRequest,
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
 * Search the whole mailbox. Saved mail shows at once, and Gmail then adds what
 * is not saved. AI prepares a better order in the background, but the list only
 * changes when the user asks, so a result never moves away from under a finger.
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
    () => mergeResults(local.data, remote.data?.results),
    [local.data, remote.data],
  );

  // Only the order is cached, so read or starred threads never look outdated
  const order = useQuery({
    queryKey: keyFor(
      'ranked',
      merged.map((r) => r.thread.id),
    ),
    queryFn: async () =>
      (await rankWithAi(query, merged, generateFn!, importanceMap)).map(
        (r) => r.thread.id,
      ),
    enabled: enabled && !!generateFn && !remote.isFetching && merged.length > 1,
    staleTime: Infinity, // the same results need no second AI request
    retry: false,
  });

  const search = JSON.stringify([accountId, query, filters]);
  const [chosen, setChosen] = useState<{ search: string; order: string[] }>();
  const chosenOrder = chosen?.search === search ? chosen.order : undefined;
  const { results, canSort } = useMemo(
    () => orderOnRequest(merged, order.data, chosenOrder),
    [merged, order.data, chosenOrder],
  );

  return {
    results,
    /** Set once a better order is ready and not used yet. */
    showBestFirst:
      canSort && order.data
        ? () => setChosen({ search, order: order.data })
        : undefined,
    isSearchingGmail: enabled && remote.isFetching,
    isGmailUnavailable: remote.isError,
    isGmailIncomplete: remote.data?.isComplete === false,
  };
};

export const useSearchContacts = (query: string) =>
  useQuery({
    queryKey: gmailKeys.contacts(query),
    queryFn: () => searchContacts(query),
    enabled: query.length >= 2,
    staleTime: TWENTY_FOUR_HOURS,
  });
