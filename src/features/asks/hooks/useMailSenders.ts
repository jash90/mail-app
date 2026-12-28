import { gmailKeys } from '@/src/features/gmail';
import {
  getSenderGroups,
  getThreadsFromSender,
} from '@/src/shared/db/repositories/threads';
import type { EmailThread } from '@/src/shared/types';
import { useQuery } from '@tanstack/react-query';
import { useCallback, useMemo } from 'react';
import { buildSenderList } from '../services/senderList';

const INBOX = ['INBOX'];
const MAX_THREADS = 2000;

/** Who the mail of the inbox is from, and all threads of one of them. */
export function useMailSenders(
  accountId: string,
  userEmail: string,
  hidden: ReadonlyMap<string, EmailThread>,
) {
  const { data: groups } = useQuery({
    queryKey: gmailKeys.senders(accountId, INBOX),
    queryFn: () => getSenderGroups(accountId, { labelIds: INBOX, userEmail }),
    enabled: !!accountId,
  });

  const senders = useMemo(
    () => buildSenderList(groups ?? [], hidden.values(), userEmail),
    [groups, hidden, userEmail],
  );

  const getThreadsFrom = useCallback(
    (email: string) =>
      getThreadsFromSender(accountId, email, {
        labelIds: INBOX,
        userEmail,
        limit: MAX_THREADS,
      }).filter(({ id }) => !hidden.has(id)),
    [accountId, userEmail, hidden],
  );

  return { senders, getThreadsFrom };
}
