import { fixTextEncoding } from '@/src/features/gmail/helpers';
import { getCorrespondent } from '@/src/shared/services/participantUtils';
import type { EmailParticipant, EmailThread } from '@/src/shared/types';

const UNKNOWN: EmailParticipant = { email: '', name: null };

/** Who a thread is with, even when the user wrote the first message. */
export const getSender = (
  { participants }: EmailThread,
  userEmail: string,
): EmailParticipant =>
  getCorrespondent(participants, userEmail) ?? participants[0] ?? UNKNOWN;

export function getSenderName(thread: EmailThread, userEmail: string): string {
  const { name, email } = getSender(thread, userEmail);
  return fixTextEncoding(name || email || 'Unknown sender');
}
