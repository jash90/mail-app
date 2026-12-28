import {
  getSenderGroups,
  getThreadsFromSender,
} from '@/src/shared/db/repositories/threads';
import { keepPreviousData, useQuery } from '@tanstack/react-query';
import { useCallback, useMemo } from 'react';
import { gmailKeys } from '../services/queryKeys';
import { buildSenderRows } from '../services/senderRows';
import { useOpenSenders } from './useOpenSenders';

const TWENTY_FOUR_HOURS = 24 * 60 * 60 * 1000;

/** The mail of a folder grouped by the address of the sender. */
export function useInboxSenders(
  accountId: string,
  userEmail: string,
  label: string,
  { enabled, selectedIds }: { enabled: boolean; selectedIds: Set<string> },
) {
  const { limits, toggle, showMore } = useOpenSenders(label);
  const queryKey = gmailKeys.senders(accountId, [label]);
  const isEnabled = enabled && !!accountId;

  const { data: senders, isError } = useQuery({
    queryKey,
    queryFn: () => getSenderGroups(accountId, { labelIds: [label], userEmail }),
    enabled: isEnabled,
    staleTime: TWENTY_FOUR_HOURS,
  });

  const { data: threadsByEmail, isError: isThreadsError } = useQuery({
    queryKey: [...queryKey, [...limits]],
    queryFn: () =>
      new Map(
        [...limits].map(([email, limit]) => [
          email,
          getThreadsFromSender(accountId, email, {
            labelIds: [label],
            userEmail,
            limit,
          }),
        ]),
      ),
    enabled: isEnabled && limits.size > 0,
    staleTime: TWENTY_FOUR_HOURS,
    gcTime: 0, // every set of open senders has its own entry
    placeholderData: keepPreviousData,
  });

  const rows = useMemo(
    () =>
      enabled ? buildSenderRows(senders ?? [], limits, threadsByEmail) : [],
    [enabled, senders, limits, threadsByEmail],
  );

  const toggleSender = useCallback(
    (email: string) => {
      // Closing would hide mail that the next batch action changes
      const hasSelected = threadsByEmail
        ?.get(email)
        ?.some(({ id }) => selectedIds.has(id));
      if (limits.has(email) && hasSelected) return;
      toggle(email);
    },
    [threadsByEmail, selectedIds, limits, toggle],
  );

  return { rows, toggleSender, showMore, isError: isError || isThreadsError };
}
