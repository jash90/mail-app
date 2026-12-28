import type { EmailParticipant } from '@/src/shared/types';

/** The first person in the thread other than the user. */
export function getCorrespondent(
  participants: EmailParticipant[],
  userEmail: string,
): EmailParticipant | undefined {
  const user = userEmail.toLowerCase();
  return participants.find(({ email }) => email.toLowerCase() !== user);
}

export function getSenderDisplayName(participants: EmailParticipant[]): string {
  return participants[0]?.name || participants[0]?.email || 'Unknown';
}
