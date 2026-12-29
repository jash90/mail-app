import { normalizeForSearch } from './text';

/** The searchable view of one demo thread. */
export interface DemoSearchDocument {
  /** Subject + senders + recipients + bodies + attachment names. */
  text: string;
  from: string;
  to: string;
  subject: string;
  labelIds: ReadonlySet<string>;
  /** Epoch ms of the newest message. */
  lastMessageAt: number;
  hasAttachment: boolean;
}

const TOKEN_RE = /(-?)(\w+):"([^"]*)"|(-?)(\w+):(\S+)|"([^"]*)"|(\S+)/g;
const DAY_MS = 86_400_000;

function relativeWindowMs(value: string): number | null {
  const match = value.match(/^(\d+)([dmy])$/);
  if (!match) return null;
  const amount = Number(match[1]);
  const unit = match[2];
  if (unit === 'd') return amount * DAY_MS;
  if (unit === 'm') return amount * 30 * DAY_MS;
  return amount * 365 * DAY_MS;
}

function matchesOperator(
  operator: string,
  rawValue: string,
  doc: DemoSearchDocument,
  labelNameToId: ReadonlyMap<string, string>,
  now: number,
): boolean {
  const value = normalizeForSearch(rawValue);
  switch (operator.toLowerCase()) {
    case 'is':
      if (value === 'unread') return doc.labelIds.has('UNREAD');
      if (value === 'read') return !doc.labelIds.has('UNREAD');
      if (value === 'starred') return doc.labelIds.has('STARRED');
      if (value === 'important') return doc.labelIds.has('IMPORTANT');
      return true;
    case 'in':
      return doc.labelIds.has(value.toUpperCase());
    case 'category':
      return doc.labelIds.has(`CATEGORY_${value.toUpperCase()}`);
    case 'label': {
      const id = labelNameToId.get(value) ?? rawValue;
      return doc.labelIds.has(id);
    }
    case 'from':
      return normalizeForSearch(doc.from).includes(value);
    case 'to':
      return normalizeForSearch(doc.to).includes(value);
    case 'subject':
      return normalizeForSearch(doc.subject).includes(value);
    case 'has':
      return value === 'attachment' ? doc.hasAttachment : true;
    case 'newer_than': {
      const window = relativeWindowMs(value);
      return window === null || doc.lastMessageAt >= now - window;
    }
    case 'older_than': {
      const window = relativeWindowMs(value);
      return window === null || doc.lastMessageAt < now - window;
    }
    default:
      // Unknown operator — treat the whole token as free text, like Gmail does.
      return normalizeForSearch(doc.text).includes(
        normalizeForSearch(`${operator}:${rawValue}`),
      );
  }
}

/**
 * Minimal offline implementation of the Gmail `q` search syntax: free-text terms (AND),
 * quoted phrases, negation and the operators the app actually sends
 * (is:, category:, label:, newer_than:) plus a few common ones (from:, to:, subject:, in:, has:).
 */
export function matchesGmailQuery(
  query: string,
  doc: DemoSearchDocument,
  labelNameToId: ReadonlyMap<string, string>,
  now: number,
): boolean {
  const haystack = normalizeForSearch(doc.text);
  for (const match of query.matchAll(TOKEN_RE)) {
    const [, negQuoted, opQuoted, valQuoted, negPlain, opPlain, valPlain] =
      match;
    const phrase = match[7];
    const word = match[8];

    let ok: boolean;
    let negate = false;
    if (opQuoted !== undefined) {
      negate = negQuoted === '-';
      ok = matchesOperator(opQuoted, valQuoted ?? '', doc, labelNameToId, now);
    } else if (opPlain !== undefined) {
      negate = negPlain === '-';
      ok = matchesOperator(opPlain, valPlain ?? '', doc, labelNameToId, now);
    } else {
      let term = phrase ?? word ?? '';
      if (term.startsWith('-') && term.length > 1) {
        negate = true;
        term = term.slice(1);
      }
      ok = haystack.includes(normalizeForSearch(term));
    }
    if (ok === negate) return false;
  }
  return true;
}
