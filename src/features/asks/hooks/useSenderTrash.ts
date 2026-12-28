import type { EmailThread } from '@/src/shared/types';
import { useCallback } from 'react';
import { Alert } from 'react-native';
import { getSender, getSenderName } from '../services/sender';
import type { MailSender } from '../services/senderList';
import type { UndoNotice } from './useUndoNotice';

/** So many mails are not deleted by a single tap. */
const CONFIRM_FROM = 20;

interface SenderTrashOptions {
  userEmail: string;
  senders: MailSender[];
  isKept: (thread: EmailThread) => boolean;
  getThreadsFrom: (email: string) => EmailThread[];
  trash: (threads: EmailThread[], more?: UndoNotice['more']) => void;
  onOpenSender: (email: string) => void;
}

/** Deletes mail, and offers the rest from the same sender after it. */
export function useSenderTrash({
  userEmail,
  senders,
  isKept,
  getThreadsFrom,
  trash,
  onOpenSender,
}: SenderTrashOptions) {
  const trashMany = useCallback(
    (threads: EmailThread[], keptCount = 0) => {
      if (threads.length === 0) return;
      if (threads.length < CONFIRM_FROM && keptCount === 0) {
        trash(threads);
        return;
      }
      Alert.alert(
        `Delete ${threads.length} mails?`,
        [
          keptCount > 0 &&
            `${keptCount} that need you or look like a bill, a ticket or an order stay.`,
          'Gmail keeps deleted mail in the trash for 30 days.',
        ]
          .filter(Boolean)
          .join(' '),
        [
          { text: 'Cancel', style: 'cancel' },
          {
            text: 'Delete',
            style: 'destructive',
            onPress: () => trash(threads),
          },
        ],
      );
    },
    [trash],
  );

  const trashSender = useCallback(
    (email: string) => {
      const threads = getThreadsFrom(email);
      const loose = threads.filter((thread) => !isKept(thread));
      if (loose.length === 0) onOpenSender(email);
      else trashMany(loose, threads.length - loose.length);
    },
    [getThreadsFrom, isKept, trashMany, onOpenSender],
  );

  const trashFromList = useCallback(
    (threads: EmailThread[]) => {
      const [first] = threads;
      if (!first) return;
      const email = getSender(first, userEmail).email.toLowerCase();
      const total =
        senders.find((sender) => sender.email === email)?.total ?? 0;
      const left = total - threads.length;
      const name = getSenderName(first, userEmail);

      trash(
        threads,
        left > 0
          ? {
              label: `Delete more from ${name} (${left})`,
              onPress: () => onOpenSender(email),
            }
          : undefined,
      );
    },
    [senders, trash, userEmail, onOpenSender],
  );

  return { trashMany, trashSender, trashFromList };
}
