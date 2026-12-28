import { BottomSheet } from '@/src/shared/components/BottomSheet';
import type { EmailThread } from '@/src/shared/types';
import { useMemo, type ReactNode } from 'react';
import type { MailSender } from '../services/senderList';
import SenderMail from './SenderMail';
import SenderPicker from './SenderPicker';

interface SenderSheetProps {
  isPickerOpen: boolean;
  /** The address whose mail is shown instead of the list of senders. */
  openSender: string | null;
  senders: MailSender[];
  infoCount: number;
  isKept: (thread: EmailThread) => boolean;
  getThreadsFrom: (email: string) => EmailThread[];
  notice?: ReactNode;
  onOpenSender: (email: string | null) => void;
  onOpenMail: (id: string) => void;
  onDelete: (threads: EmailThread[]) => void;
  onDeleteSender: (email: string) => void;
  onDeleteInfo: () => void;
  onClose: () => void;
}

/**
 * Deletes everything of one sender. One sheet with changing content, because
 * iOS does not open a sheet while another one closes.
 */
export default function SenderSheet({
  isPickerOpen,
  openSender,
  senders,
  infoCount,
  isKept,
  getThreadsFrom,
  notice,
  onOpenSender,
  onOpenMail,
  onDelete,
  onDeleteSender,
  onDeleteInfo,
  onClose,
}: SenderSheetProps) {
  const sender =
    openSender === null
      ? undefined
      : senders.find(({ email }) => email === openSender);
  // A sender may have thousands of mails
  const threads = useMemo(
    () => (openSender === null ? [] : getThreadsFrom(openSender)),
    [openSender, getThreadsFrom],
  );

  return (
    <BottomSheet
      isOpen={isPickerOpen || !!sender}
      title={sender ? `${sender.name} (${sender.total})` : 'Delete by sender'}
      hint={
        sender
          ? undefined
          : 'The bin leaves what needs you and what looks like a bill, a ticket or an order. Tap a sender to see the mail.'
      }
      notice={notice}
      onClose={sender && isPickerOpen ? () => onOpenSender(null) : onClose}
    >
      {sender ? (
        <SenderMail
          key={sender.email}
          threads={threads}
          isKept={isKept}
          onOpenMail={onOpenMail}
          onDelete={onDelete}
        />
      ) : (
        <SenderPicker
          senders={senders}
          infoCount={infoCount}
          onOpenSender={onOpenSender}
          onDeleteSender={onDeleteSender}
          onDeleteInfo={onDeleteInfo}
        />
      )}
    </BottomSheet>
  );
}
