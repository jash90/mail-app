import { gmailKeys } from '@/src/features/gmail';
import { useQuery } from '@tanstack/react-query';
import { loadAsks } from '../services/loadAsks';

/** Part of the inbox key, so that sync refreshes it. */
export const getAsksKey = (accountId: string) =>
  [...gmailKeys.threads(accountId, ['INBOX']), 'asks'] as const;

/** Inbox threads that need the user or may do so. */
export function useAsks(accountId: string) {
  return useQuery({
    queryKey: getAsksKey(accountId),
    queryFn: () => loadAsks(accountId, new Date()),
    enabled: !!accountId,
  });
}
