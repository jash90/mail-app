/** Fixture types for the dev-only demo mailbox. All data is fictional. */

export interface DemoContact {
  name: string;
  email: string;
}

/** Gmail label ids used by the demo mailbox (system ids + the demo's user labels). */
export type DemoLabelId =
  | 'INBOX'
  | 'SENT'
  | 'UNREAD'
  | 'STARRED'
  | 'IMPORTANT'
  | 'TRASH'
  | 'CATEGORY_PERSONAL'
  | 'CATEGORY_SOCIAL'
  | 'CATEGORY_PROMOTIONS'
  | 'CATEGORY_UPDATES'
  | 'CATEGORY_FORUMS'
  | 'Label_work'
  | 'Label_bills'
  | 'Label_travel';

export interface DemoAttachmentFixture {
  filename: string;
  mimeType: string;
  size: number;
}

export interface DemoMessageFixture {
  from: DemoContact;
  to: DemoContact[];
  cc?: DemoContact[];
  /** Whole days before "today" (0 = today). */
  daysAgo: number;
  /** Local time of day, `HH:MM`. Clamped to the past when it falls later than "now". */
  at: string;
  /** Plain text; paragraphs separated by a blank line. */
  body: string;
  attachments?: DemoAttachmentFixture[];
  /** Marks the message as an automatic reply (`Auto-Submitted: auto-replied`). */
  autoReply?: boolean;
}

export interface DemoThreadFixture {
  /** Stable slug, used by tests and docs. */
  key: string;
  subject: string;
  /** Labels on messages received by the demo user (INBOX, categories, user labels). */
  labels: DemoLabelId[];
  unread?: boolean;
  starred?: boolean;
  /** Adds `List-Id` / `List-Unsubscribe` headers so the app classifies it as a newsletter. */
  newsletter?: boolean;
  /** Ready "AI" summary returned by the demo AI provider (Polish, max ~500 chars). */
  summary: string;
  messages: DemoMessageFixture[];
}
