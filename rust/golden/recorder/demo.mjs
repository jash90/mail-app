// Exports the demo mailbox and records what the app makes of all of it.
import { DEMO_THREADS, DEMO_USER } from '../demo-source/fixtures/index.ts';
import { DemoMailbox } from '../demo-source/services/mailbox.ts';
import { base64UrlEncodeUtf8 } from '../demo-source/services/text.ts';
import { load, ROOT } from './app.mjs';
import { callBuildMailRows } from './cases/mailRows.mjs';
import { at } from './clock.mjs';
import { toRecorded } from './format.mjs';
import {
  COURIER_THREAD,
  NEWSLETTER_HTML,
  NEWSLETTER_THREAD,
} from './extraThreads.mjs';

/** 08:20 in Warsaw, earlier than the last mails of the day claim to be. */
const NOW = '2026-12-28T07:20:00.000Z';
export const DEMO_ZONE = 'Europe/Warsaw';

const FIXTURES = [...DEMO_THREADS, NEWSLETTER_THREAD, COURIER_THREAD];

const transform = 'src/features/gmail/threads/transform.ts';
const messages = 'src/features/gmail/services/messages.ts';
const mailRows = 'src/features/asks/services/mailRows.ts';

export const recordDemo = () =>
  at({ now: NOW }, async () => {
    const { mapGmailThreadToEmailThread } = await load(transform);
    const { parseGmailMessage } = await load(messages);
    const { buildMailRows } = await load(mailRows);

    const mailbox = await exportMailbox();
    const accountId = mailbox.user.id;
    const mapped = mailbox.threads.map((thread) =>
      mapGmailThreadToEmailThread(accountId, thread),
    );
    const moment = { zone: DEMO_ZONE, now: NOW };

    const threadCases = mailbox.threads.map((thread, index) => ({
      name: FIXTURES[index].key,
      ...moment,
      args: { accountId, thread: thread.id },
      result: toRecorded(mapped[index]),
    }));
    const messageCases = mailbox.threads.flatMap((thread, index) =>
      thread.messages.map((message, position) => ({
        name: `${FIXTURES[index].key} ${position + 1}`,
        args: { accountId, message: message.id },
        result: toRecorded(parseGmailMessage(accountId, message)),
      })),
    );

    const rowCase = (name, threads, openKeys) => ({
      name,
      ...moment,
      args: {
        threads: threads.map(({ id }) => id),
        userEmail: mailbox.user.email,
        openKeys,
        askIds: [],
      },
      result: callBuildMailRows(buildMailRows, {
        threads,
        userEmail: mailbox.user.email,
        openKeys,
        askIds: [],
      }),
    });
    const closedAndOpen = (name, threads) => {
      const closed = rowCase(`${name}, bundles closed`, threads, []);
      const bundles = closed.result.filter(({ kind }) => kind === 'bundle');
      if (bundles.length === 0) throw new Error('No bundle to open');
      const keys = bundles.map(({ key }) => key);
      return [closed, rowCase(`${name}, bundles open`, threads, keys)];
    };
    const newestFirst = mapped.toSorted((a, b) =>
      b.last_message_at.localeCompare(a.last_message_at),
    );
    const inbox = newestFirst.filter((t) => !t.is_archived && !t.is_trashed);

    return [
      { file: 'demo/mailbox.json', mailbox },
      {
        file: 'demo/threads.json',
        source: transform,
        name: 'mapGmailThreadToEmailThread',
        cases: threadCases,
      },
      {
        file: 'demo/messages.json',
        source: messages,
        name: 'parseGmailMessage',
        cases: messageCases,
      },
      {
        file: 'demo/rows.json',
        source: mailRows,
        name: 'buildMailRows',
        cases: [
          ...closedAndOpen('inbox', inbox),
          ...closedAndOpen('all mail', newestFirst),
        ],
      },
    ];
  });

async function exportMailbox() {
  const mailbox = new DemoMailbox({ now: Date.now(), threads: FIXTURES });
  // Ids are given out in the order of the fixtures
  const threads = mailbox
    .listThreads({ maxResults: FIXTURES.length })
    .threads.map(({ id }) => mailbox.getThread(id))
    .sort((a, b) => a.id.localeCompare(b.id));
  if (threads.length !== FIXTURES.length)
    throw new Error('The mailbox hides a thread');

  const newsletter = threads[FIXTURES.indexOf(NEWSLETTER_THREAD)].messages[0];
  replaceHtml(newsletter, await Bun.file(`${ROOT}${NEWSLETTER_HTML}`).text());

  const sentAt = {};
  for (const [index, { messages }] of FIXTURES.entries())
    for (const [position, { daysAgo, at }] of messages.entries())
      sentAt[threads[index].messages[position].id] = { daysAgo, at };

  return {
    source: 'rust/golden/demo-source',
    now: NOW,
    zone: DEMO_ZONE,
    user: DEMO_USER,
    labels: mailbox.listLabels(),
    threads,
    sentAt,
  };
}

/** The fixtures only make HTML out of their text. */
function replaceHtml(message, html) {
  const part = message.payload.parts.find((p) => p.mimeType === 'text/html');
  message.sizeEstimate += html.length - part.body.size;
  part.body = { size: html.length, data: base64UrlEncodeUtf8(html) };
}
