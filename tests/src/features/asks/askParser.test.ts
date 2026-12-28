import { parseAskAnswer } from '@/src/features/asks/services/askParser';

const source = (snippet: string) => ({
  from: 'Biblioteka <a@example.com>',
  subject: 'Zwrot książek',
  snippet,
  sentAt: '2026-12-26T10:00:00.000Z',
});

const mail = source('Za 3 dni mija termin zwrotu: „Czysty kod”.');

const ask = {
  id: 1,
  status: 'ask',
  request: 'Oddaj książki',
  quote: 'mija termin zwrotu',
  kind: 'deadline',
  date: '2026-12-29',
  time: null,
};

const parseOne = (item: object) =>
  parseAskAnswer(JSON.stringify([item]), [mail])[0];

describe('parseAskAnswer', () => {
  it('reads an answer wrapped in other text', () => {
    const answer = `Here you go:\n\`\`\`json\n${JSON.stringify([ask])}\n\`\`\``;

    expect(parseAskAnswer(answer, [mail])).toEqual([
      {
        status: 'ask',
        ask: {
          request: 'Oddaj książki',
          quote: 'mija termin zwrotu',
          kind: 'deadline',
          date: '2026-12-29',
          time: null,
        },
      },
    ]);
  });

  it('accepts a quote with other punctuation', () => {
    const item = { ...ask, quote: 'termin zwrotu - "Czysty kod"' };
    expect(parseOne(item)).toMatchObject({ status: 'ask' });
  });

  it('does not trust a request whose quote is not in the mail', () => {
    expect(parseOne({ ...ask, quote: 'Zapłać 500 zł' })).toEqual({
      status: 'unsure',
    });
    expect(parseOne({ ...ask, quote: '' })).toEqual({ status: 'unsure' });
  });

  it('drops impossible dates and times, not the ask', () => {
    const item = { ...ask, date: '2026-02-31', time: 'evening' };
    expect(parseOne(item)).toMatchObject({
      status: 'ask',
      ask: { date: null, time: null },
    });
  });

  it('matches answers by id and leaves skipped mail unanswered', () => {
    const answer = JSON.stringify([
      { id: 3, status: 'info' },
      { id: 1, status: 'person' },
      { id: 9, status: 'info' },
    ]);
    expect(parseAskAnswer(answer, [mail, mail, mail])).toEqual([
      { status: 'person' },
      null,
      { status: 'info' },
    ]);
  });

  it.each(['', 'Sorry, I cannot help.', '[{"id": 1,', '{"id": 1}'])(
    'gives no verdict for %j',
    (answer) => {
      expect(parseAskAnswer(answer, [mail])).toEqual([null]);
    },
  );
});
