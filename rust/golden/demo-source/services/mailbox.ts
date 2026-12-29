import type {
  GmailLabel,
  GmailMessage,
  GmailThread,
} from '@/src/features/gmail';
import { DEMO_LABELS } from '../fixtures/labels';
import { DEMO_THREADS, ME } from '../fixtures';
import type { DemoLabelId, DemoThreadFixture } from '../types';
import {
  buildPayload,
  header,
  hexId,
  threadTimestamps,
} from './messageBuilder';
import { matchesGmailQuery, type DemoSearchDocument } from './query';
import {
  base64DecodeUtf8,
  formatAddress,
  htmlToText,
  makeSnippet,
  normalizeForSearch,
  textToHtml,
} from './text';

export type DemoMessageFormat = 'full' | 'metadata' | 'minimal';

interface DemoThreadRecord {
  id: string;
  messages: GmailMessage[];
  /** Plain text bodies by message id (for search). */
  bodies: Map<string, string>;
}

export interface DemoListOptions {
  labelIds?: string[];
  q?: string;
  maxResults?: number;
  pageToken?: string;
}

export interface CreateDemoMailboxOptions {
  /** "Now" used to place fixture messages on the timeline. Defaults to `Date.now()`. */
  now?: number;
  threads?: DemoThreadFixture[];
}

const MINUTE_MS = 60_000;
const THREAD_ID_PREFIX = '19a3c0de';
const MESSAGE_ID_PREFIX = '19a3d0de';
const SYSTEM_RECEIVED_LABELS = new Set<DemoLabelId>([
  'INBOX',
  'IMPORTANT',
  'CATEGORY_PERSONAL',
  'CATEGORY_SOCIAL',
  'CATEGORY_PROMOTIONS',
  'CATEGORY_UPDATES',
  'CATEGORY_FORUMS',
]);

/**
 * In-memory, mutable Gmail mailbox built from the fictional fixtures. Serves the same JSON
 * shapes as the Gmail REST API, so the app's real sync/parse/store code runs unchanged.
 */
export class DemoMailbox {
  readonly now: number;
  private readonly threads = new Map<string, DemoThreadRecord>();
  private readonly labelNameToId: Map<string, string>;
  private messageCounter = 0;
  private threadCounter = 0;
  private historyCounter = 910_000;

  constructor(options: CreateDemoMailboxOptions = {}) {
    this.now = options.now ?? Date.now();
    this.labelNameToId = new Map(
      DEMO_LABELS.flatMap((l) => [
        [normalizeForSearch(l.name), l.id],
        [normalizeForSearch(l.id), l.id],
      ]),
    );
    for (const fixture of options.threads ?? DEMO_THREADS) {
      this.addFixtureThread(fixture);
    }
  }

  get accountEmail(): string {
    return ME.email;
  }

  get historyId(): string {
    return String(this.historyCounter);
  }

  // ── Reads ───────────────────────────────────────────────────────────

  listThreads(options: DemoListOptions = {}): {
    threads: { id: string; snippet: string; historyId: string }[];
    nextPageToken?: string;
    resultSizeEstimate: number;
  } {
    const labelIds = options.labelIds ?? [];
    const matching = [...this.threads.values()]
      .filter((t) => {
        const labels = this.threadLabels(t);
        // Gmail hides trashed threads unless TRASH is requested explicitly.
        if (labels.has('TRASH') && !labelIds.includes('TRASH')) return false;
        if (!labelIds.every((id) => labels.has(id))) return false;
        return options.q
          ? matchesGmailQuery(
              options.q,
              this.searchDocument(t),
              this.labelNameToId,
              this.now,
            )
          : true;
      })
      .sort((a, b) => this.lastMessageAt(b) - this.lastMessageAt(a));

    const offset = Number(options.pageToken ?? 0) || 0;
    const limit = options.maxResults ?? 100;
    const page = matching.slice(offset, offset + limit);
    const nextOffset = offset + page.length;

    return {
      threads: page.map((t) => ({
        id: t.id,
        snippet: t.messages[t.messages.length - 1]!.snippet,
        historyId: this.historyId,
      })),
      nextPageToken:
        nextOffset < matching.length ? String(nextOffset) : undefined,
      resultSizeEstimate: matching.length,
    };
  }

  getThread(
    id: string,
    format: DemoMessageFormat = 'full',
  ): GmailThread | null {
    const record = this.threads.get(id);
    if (!record) return null;
    return {
      id: record.id,
      historyId: this.historyId,
      messages: record.messages.map((m) => this.formatMessage(m, format)),
    };
  }

  getMessage(
    id: string,
    format: DemoMessageFormat = 'full',
  ): GmailMessage | null {
    for (const record of this.threads.values()) {
      const message = record.messages.find((m) => m.id === id);
      if (message) return this.formatMessage(message, format);
    }
    return null;
  }

  listLabels(): GmailLabel[] {
    return DEMO_LABELS.map((l) => this.getLabel(l.id)!);
  }

  getLabel(
    id: string,
  ): (GmailLabel & { threadsTotal: number; threadsUnread: number }) | null {
    const def = DEMO_LABELS.find((l) => l.id === id);
    if (!def) return null;
    const messages = [...this.threads.values()].flatMap((t) => t.messages);
    const withLabel = messages.filter((m) => m.labelIds.includes(id));
    const threads = [...this.threads.values()].filter((t) =>
      this.threadLabels(t).has(id),
    );
    return {
      id: def.id,
      name: def.name,
      type: def.type,
      color: def.color,
      messageListVisibility: 'show',
      labelListVisibility: 'labelShow',
      messagesTotal: withLabel.length,
      messagesUnread: withLabel.filter((m) => m.labelIds.includes('UNREAD'))
        .length,
      threadsTotal: threads.length,
      threadsUnread: threads.filter((t) => this.threadLabels(t).has('UNREAD'))
        .length,
    };
  }

  profile() {
    const all = [...this.threads.values()];
    return {
      emailAddress: this.accountEmail,
      historyId: this.historyId,
      threadsTotal: all.length,
      messagesTotal: all.reduce((n, t) => n + t.messages.length, 0),
    };
  }

  // ── Writes ──────────────────────────────────────────────────────────

  modifyThread(
    id: string,
    add: string[] = [],
    remove: string[] = [],
  ): GmailThread | null {
    const record = this.threads.get(id);
    if (!record) return null;
    for (const message of record.messages) applyLabels(message, add, remove);
    this.historyCounter++;
    return this.getThread(id, 'minimal');
  }

  modifyMessage(
    id: string,
    add: string[] = [],
    remove: string[] = [],
  ): GmailMessage | null {
    for (const record of this.threads.values()) {
      const message = record.messages.find((m) => m.id === id);
      if (message) {
        applyLabels(message, add, remove);
        this.historyCounter++;
        return this.formatMessage(message, 'minimal');
      }
    }
    return null;
  }

  deleteThread(id: string): boolean {
    this.historyCounter++;
    return this.threads.delete(id);
  }

  /** Accepts the base64url RFC 2822 message the app builds in `createRawEmail`. */
  send(
    raw: string,
    threadId?: string,
  ): { id: string; threadId: string; labelIds: string[] } {
    const mime = base64DecodeUtf8(raw);
    const [headerBlock = ''] = mime.split('\r\n\r\n');
    const headers = new Map(
      headerBlock
        .split('\r\n')
        .map((line) => line.match(/^([\w-]+):\s*(.*)$/))
        .filter((m): m is RegExpMatchArray => m !== null)
        .map((m) => [m[1]!.toLowerCase(), m[2]!]),
    );
    const encodedBody =
      mime
        .split('Content-Transfer-Encoding: base64\r\n\r\n')
        .pop()
        ?.split('\r\n--')[0] ?? '';
    const html = base64DecodeUtf8(encodedBody.trim());
    const text = htmlToText(html);

    let record = threadId ? this.threads.get(threadId) : undefined;
    if (!record) {
      record = {
        id: hexId(THREAD_ID_PREFIX, ++this.threadCounter),
        messages: [],
        bodies: new Map(),
      };
      this.threads.set(record.id, record);
    }

    const id = hexId(MESSAGE_ID_PREFIX, ++this.messageCounter);
    const internalDate = Math.max(
      Date.now(),
      this.lastMessageAt(record) + MINUTE_MS,
    );
    const messageHeaders = [
      header('From', formatAddress(ME)),
      header('To', headers.get('to') ?? ''),
      header('Subject', headers.get('subject') ?? ''),
      header('Date', new Date(internalDate).toUTCString()),
      header('Message-ID', `<demo-${id}@mail.example.com>`),
      ...(headers.get('in-reply-to')
        ? [header('In-Reply-To', headers.get('in-reply-to')!)]
        : []),
    ];
    const message: GmailMessage = {
      id,
      threadId: record.id,
      labelIds: ['SENT'],
      snippet: makeSnippet(text),
      historyId: String(++this.historyCounter),
      internalDate: String(internalDate),
      sizeEstimate: mime.length,
      payload: buildPayload(id, messageHeaders, text, html, {}),
    };
    record.messages.push(message);
    record.bodies.set(id, text);
    return { id, threadId: record.id, labelIds: message.labelIds };
  }

  // ── Internals ───────────────────────────────────────────────────────

  private addFixtureThread(fixture: DemoThreadFixture): void {
    const threadId = hexId(THREAD_ID_PREFIX, ++this.threadCounter);
    const stamps = threadTimestamps(this.now, fixture.messages);
    const record: DemoThreadRecord = {
      id: threadId,
      messages: [],
      bodies: new Map(),
    };
    const lastReceivedIndex = fixture.messages.reduce(
      (last, m, i) => (m.from.email !== ME.email ? i : last),
      -1,
    );
    let previousMessageId: string | null = null;

    fixture.messages.forEach((m, index) => {
      const id = hexId(MESSAGE_ID_PREFIX, ++this.messageCounter);
      const fromMe = m.from.email === ME.email;
      const internalDate = stamps[index]!;
      const headerMessageId = `<demo-${id}@mail.example.com>`;

      const labelIds = new Set<string>(
        fromMe
          ? [
              'SENT',
              ...fixture.labels.filter((l) => !SYSTEM_RECEIVED_LABELS.has(l)),
            ]
          : fixture.labels,
      );
      if (fixture.unread && index === lastReceivedIndex) labelIds.add('UNREAD');
      if (fixture.starred && index === fixture.messages.length - 1)
        labelIds.add('STARRED');

      const headers = [
        header('From', formatAddress(m.from)),
        header('To', m.to.map(formatAddress).join(', ')),
        ...(m.cc?.length
          ? [header('Cc', m.cc.map(formatAddress).join(', '))]
          : []),
        header(
          'Subject',
          index === 0 ? fixture.subject : `Re: ${fixture.subject}`,
        ),
        header('Date', new Date(internalDate).toUTCString()),
        header('Message-ID', headerMessageId),
        ...(previousMessageId
          ? [
              header('In-Reply-To', previousMessageId),
              header('References', previousMessageId),
            ]
          : []),
        ...(fixture.newsletter
          ? [
              header('List-Id', `<${m.from.email.split('@')[1]}>`),
              header(
                'List-Unsubscribe',
                `<mailto:unsubscribe@${m.from.email.split('@')[1]}>`,
              ),
            ]
          : []),
        ...(m.autoReply ? [header('Auto-Submitted', 'auto-replied')] : []),
      ];
      const html = textToHtml(m.body);
      const attachmentBytes = (m.attachments ?? []).reduce(
        (n, a) => n + a.size,
        0,
      );

      record.messages.push({
        id,
        threadId,
        labelIds: [...labelIds],
        snippet: makeSnippet(m.body),
        historyId: String(++this.historyCounter),
        internalDate: String(internalDate),
        sizeEstimate: m.body.length + html.length + attachmentBytes + 1_200,
        payload: buildPayload(id, headers, m.body, html, m),
      });
      record.bodies.set(
        id,
        `${m.body}\n${(m.attachments ?? []).map((a) => a.filename).join(' ')}`,
      );
      previousMessageId = headerMessageId;
    });

    this.threads.set(threadId, record);
  }

  private formatMessage(
    message: GmailMessage,
    format: DemoMessageFormat,
  ): GmailMessage {
    if (format === 'full') return structuredCloneJson(message);
    const { parts: _parts, ...payload } = message.payload;
    return {
      ...structuredCloneJson(message),
      payload:
        format === 'metadata'
          ? { ...structuredCloneJson(payload), body: { size: 0 } }
          : { ...structuredCloneJson(payload), headers: [], body: { size: 0 } },
    };
  }

  private threadLabels(record: DemoThreadRecord): Set<string> {
    return new Set(record.messages.flatMap((m) => m.labelIds));
  }

  private lastMessageAt(record: DemoThreadRecord): number {
    const last = record.messages[record.messages.length - 1];
    return last ? Number(last.internalDate) : 0;
  }

  private searchDocument(record: DemoThreadRecord): DemoSearchDocument {
    const headerValues = (name: string) =>
      record.messages
        .map((m) => m.payload.headers.find((h) => h.name === name)?.value ?? '')
        .join(' ');
    const subject = headerValues('Subject');
    const from = headerValues('From');
    const to = `${headerValues('To')} ${headerValues('Cc')}`;
    return {
      text: [subject, from, to, ...record.bodies.values()].join('\n'),
      subject,
      from,
      to,
      labelIds: this.threadLabels(record),
      lastMessageAt: this.lastMessageAt(record),
      hasAttachment: record.messages.some((m) =>
        m.payload.parts?.some((p) => p.filename !== ''),
      ),
    };
  }
}

function applyLabels(message: GmailMessage, add: string[], remove: string[]) {
  const labels = new Set(message.labelIds);
  for (const id of remove) labels.delete(id);
  for (const id of add) labels.add(id);
  message.labelIds = [...labels];
}

function structuredCloneJson<T>(value: T): T {
  return JSON.parse(JSON.stringify(value)) as T;
}

export function createDemoMailbox(
  options?: CreateDemoMailboxOptions,
): DemoMailbox {
  return new DemoMailbox(options);
}
