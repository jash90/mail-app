import type { AskItem } from '@/src/features/asks/services/askSections';
import { getProofs } from '@/src/features/asks/services/proofMail';
import type { EmailThread } from '@/src/shared/types';

const mail = (subject: string, day: number, email = 'host@example.com') =>
  ({
    id: subject,
    subject,
    participants: [{ email, name: null }],
    last_message_at: `2026-12-${day}T08:00:00.000Z`,
  }) as EmailThread;

const ask = { thread: mail('Server down', 20) } as AskItem;

const subjects = (records: EmailThread[], info: EmailThread[]) =>
  getProofs([ask], { records, info }).map(({ subject }) => subject);

describe('getProofs', () => {
  it('takes receipts of anyone from after the oldest ask', () => {
    expect(
      subjects(
        [
          mail('Your receipt', 21, 'pay@example.com'),
          mail('Your old receipt', 19, 'pay@example.com'),
          mail('Server created', 22),
        ],
        [mail('Payment received', 22, 'pay@example.com')],
      ),
    ).toEqual(['Payment received', 'Your receipt']);
  });

  it('believes only the one who reported a fault that it is gone', () => {
    expect(
      subjects(
        [],
        [
          mail('Server (a) revived.', 21, 'Host@example.com'),
          mail('Incident resolved', 21, 'other@example.com'),
          mail('Deployment successful', 23),
        ],
      ),
    ).toEqual(['Server (a) revived.']);
  });

  it('has nothing to prove without asks', () => {
    expect(getProofs([], { records: [mail('Receipt', 22)], info: [] })).toEqual(
      [],
    );
  });
});
