import { parseMatters } from '@/src/features/asks/services/matterParser';
import type { EmailThread } from '@/src/shared/types';

const mail = (id: string, sentAt: string) =>
  ({ id, subject: `Subject ${id}`, last_message_at: sentAt }) as EmailThread;

const THREADS = ['a', 'b', 'c'].map((id) => mail(id, '2026-12-27'));
const LATER = [mail('receipt', '2026-12-28'), mail('old', '2026-12-01')];

const parse = (answer: string) => parseMatters(answer, THREADS, LATER);

describe('parseMatters', () => {
  it('reads matters in order, also with words around the list', () => {
    const answer =
      'Here you go:\n```json\n[{"ids":[3,1],"title":" Pay ","effect":"Projects stop","urgent":true},{"ids":[2],"title":"Reply","effect":null}]\n```';

    expect(parse(answer)).toEqual([
      {
        threadIds: ['c', 'a'],
        title: 'Pay',
        effect: 'Projects stop',
        isUrgent: true,
        settledBy: null,
      },
      {
        threadIds: ['b'],
        title: 'Reply',
        effect: null,
        isUrgent: false,
        settledBy: null,
      },
    ]);
  });

  it('uses a mail once and ignores mail that does not exist', () => {
    const answer = '[{"ids":[1,9]},{"ids":[1]},{"ids":"x"},null,{"ids":["2"]}]';

    expect(parse(answer)?.map((m) => m.threadIds)).toEqual([['a'], ['b']]);
  });

  it('believes only later mail that a matter is over', () => {
    const answer =
      '[{"ids":[1],"settledBy":1},{"ids":[2],"settledBy":2},{"ids":[3],"settledBy":7}]';

    expect(parse(answer)?.map((m) => m.settledBy)).toEqual([
      'Subject receipt',
      null,
      null,
    ]);
  });

  it('keeps the other matters when one is broken', () => {
    const answer =
      '[{"ids":[1],"title":"Renew "deploy""},{"ids":[2],"title":"Reply"}]';

    expect(parse(answer)?.map((m) => m.threadIds)).toEqual([['b']]);
  });

  it('returns null when nothing can be read', () => {
    expect(parse('Sorry, I cannot help.')).toBeNull();
    expect(parse('[]')).toBeNull();
  });
});
