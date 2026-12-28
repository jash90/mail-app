import type { AskVerdict } from '@/src/shared/types/asks';
import type { AskSource } from './askPrompt';

const DATE = /^\d{4}-\d{2}-\d{2}$/;
const TIME = /^\d{1,2}:\d{2}(\s*[-–]\s*\d{1,2}:\d{2})?$/;

const text = (value: unknown) =>
  typeof value === 'string' ? value.trim() : '';

const matching = (value: unknown, pattern: RegExp) =>
  pattern.test(text(value)) ? text(value) : null;

const isRealDate = (date: string) =>
  !Number.isNaN(Date.parse(`${date}T00:00:00Z`)) &&
  new Date(`${date}T00:00:00Z`).toISOString().startsWith(date);

/** Letters and digits only, since models change quotes, dashes and spaces. */
const normalize = (value: string) =>
  value.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');

const isQuoted = (quote: string, { subject, snippet }: AskSource) =>
  normalize(quote) !== '' &&
  normalize(`${subject} ${snippet}`).includes(normalize(quote));

function toVerdict(
  item: Record<string, unknown>,
  source: AskSource,
): AskVerdict | null {
  switch (item.status) {
    case 'unsure':
    case 'person':
    case 'record':
    case 'info':
      return { status: item.status };
    case 'ask': {
      const request = text(item.request);
      const quote = text(item.quote);
      // Without the words of the mail the request may be made up
      if (!request || !isQuoted(quote, source)) return { status: 'unsure' };

      const date = matching(item.date, DATE);
      return {
        status: 'ask',
        ask: {
          request,
          quote,
          kind: item.kind === 'event' ? 'event' : 'deadline',
          date: date && isRealDate(date) ? date : null,
          time: matching(item.time, TIME),
        },
      };
    }
    default:
      return null;
  }
}

/**
 * Read the answer to buildAskMessages. A mail the AI skipped or answered in an
 * unknown way gets null, so that it is asked about again.
 */
export function parseAskAnswer(
  answer: string,
  sources: AskSource[],
): (AskVerdict | null)[] {
  const verdicts: (AskVerdict | null)[] = sources.map(() => null);
  const json = answer.slice(answer.indexOf('['), answer.lastIndexOf(']') + 1);

  let items: unknown;
  try {
    items = JSON.parse(json);
  } catch {
    return verdicts;
  }
  if (!Array.isArray(items)) return verdicts;

  for (const item of items) {
    if (typeof item !== 'object' || item === null) continue;
    const index = Number((item as Record<string, unknown>).id) - 1;
    const source = sources[index];
    if (source) {
      verdicts[index] = toVerdict(item as Record<string, unknown>, source);
    }
  }
  return verdicts;
}
