/** What the reader has to do because of a mail. */
export interface Ask {
  /** A short instruction in the language of the mail. */
  request: string;
  /** The words of the mail it comes from. */
  quote: string;
  /** An event is over once its day passes, a missed deadline still matters. */
  kind: 'deadline' | 'event';
  /** YYYY-MM-DD */
  date: string | null;
  /** HH:MM, or a range such as 09:00-15:00 */
  time: string | null;
}

/** The answer of the AI for one thread. */
export type AskVerdict =
  | { status: 'ask'; ask: Ask }
  /** Someone unknown wants something, or the AI cannot tell. */
  | { status: 'unsure' }
  /** From a person, with nothing to do. */
  | { status: 'person' }
  /** Nothing to do, but worth keeping: a booking, a bill, a statement. */
  | { status: 'record' }
  | { status: 'info' };

export interface AskRecord {
  verdict: AskVerdict;
  /** The message the verdict is about. A newer one needs a new verdict. */
  lastMessageAt: string;
  /** The instructions the verdict was given under. */
  version?: number;
  /** What the user decided, which wins over the verdict. */
  choice?: 'done' | 'dismissed' | 'added';
}

/** Asks about one and the same thing, such as three reminders for a bill. */
export interface Matter {
  threadIds: string[];
  /** A short instruction in the language of the mail. */
  title: string | null;
  /** What happens when the user does nothing, when the mail says so. */
  effect: string | null;
  isUrgent: boolean;
  /** Subject of a later mail that shows the matter is over. */
  settledBy: string | null;
}

/** The matters of one day, the most serious first. */
export interface MatterOrder {
  /** YYYY-MM-DD. What is serious changes with the date. */
  day: string;
  /** The thread versions the AI was shown. */
  seen: string[];
  matters: Matter[];
}
