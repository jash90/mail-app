import { ME, thread } from './threads.mjs';
import { garbled } from './values.mjs';

/** Rows with the threads given by their ids. */
export const toRows = (rows) =>
  rows.map((row) => {
    if (row.kind === 'mail') return { ...row, thread: row.thread.id };
    if (row.kind === 'bundle')
      return { ...row, threads: row.threads.map(({ id }) => id) };
    return row;
  });

export const callBuildMailRows = (
  buildMailRows,
  { threads, userEmail, openKeys, askIds },
) =>
  toRows(
    buildMailRows(threads, {
      userEmail,
      openKeys: new Set(openKeys),
      askIds: new Set(askIds),
      now: new Date(),
    }),
  );

const from = (email, name = null) => [{ name, email }];
const bot = from('bot@example.com');
const ola = from('ola@example.com', 'Ola');

/** Local time, so that every zone gets the same days. */
const local = (...parts) => new Date(...parts).toISOString();

function cases() {
  const now = local(2026, 11, 28, 9, 0);
  const rows = (threads, rest = {}) => ({
    now,
    threads,
    userEmail: ME,
    openKeys: [],
    askIds: [],
    ...rest,
  });

  const mixed = [
    thread('bot-1', bot, local(2026, 11, 28, 8, 5)),
    thread('ola', ola, local(2026, 11, 28, 7, 0)),
    thread('bot-ask', bot, local(2026, 11, 28, 6, 30)),
    thread('bot-2', bot, local(2026, 11, 28, 6, 0)),
    thread('bot-3', bot, local(2026, 11, 27, 23, 59)),
    thread('old', ola, local(2025, 11, 31, 12, 0)),
  ];
  const today = (hour, minute) => local(2026, 11, 28, hour, minute);
  // Fixed moments, which fall on different days per zone
  const nightly = [0, 1, 2, 3, 4, 5, 6, 7].map((hours) =>
    thread(
      `night-${hours}`,
      hours % 2 ? ola : bot,
      new Date(Date.UTC(2026, 9, 25, 6 - hours, 15)).toISOString(),
    ),
  );

  return {
    nothing: rows([]),
    'bundles closed': rows(mixed, { askIds: ['bot-ask'] }),
    'a bundle open': rows(mixed, {
      askIds: ['bot-ask'],
      openKeys: ['2026-12-28:bot@example.com'],
    }),
    'no asks': rows(mixed),
    'keys of other days open nothing': rows(mixed, {
      openKeys: ['2026-12-27:bot@example.com', 'bot@example.com', '2026-12-28'],
    }),
    'every thread is an ask': rows(mixed, {
      askIds: mixed.map(({ id }) => id),
    }),
    'a bundle has the name and time of its first mail': rows([
      thread('a', from('x@example.com', garbled('Żaneta')), today(8, 30)),
      thread('b', from('x@example.com', 'Bank'), today(8, 0)),
      thread('c', from('x@example.com'), today(7, 0)),
    ]),
    'letter case makes another sender': rows([
      thread('a', from('X@example.com'), today(8, 0)),
      thread('b', from('x@example.com'), today(7, 0)),
    ]),
    'senders without an address': rows(
      [thread('a', from(''), today(8, 0)), thread('b', from(''), today(7, 0))],
      { openKeys: ['2026-12-28:'] },
    ),
    'the user writing to nobody else': rows([
      thread('a', [], today(8, 0)),
      thread('b', [], today(7, 0)),
    ]),
    'threads out of order': rows([
      thread('a', bot, today(6, 0)),
      thread('b', ola, local(2026, 11, 20, 12, 0)),
      thread('c', bot, today(8, 0)),
      thread('d', ola, local(2026, 11, 20, 13, 0)),
    ]),
    'two senders with a bundle each': rows(
      [
        thread('a', bot, today(8, 0)),
        thread('b', ola, today(7, 0)),
        thread('c', bot, today(6, 0)),
        thread('d', ola, today(5, 0)),
      ],
      { openKeys: ['2026-12-28:ola@example.com'] },
    ),
    'the night the clocks change in Warsaw': {
      ...rows(nightly, {
        openKeys: ['2026-10-25:bot@example.com', '2026-10-24:ola@example.com'],
      }),
      now: '2026-10-25T07:00:00.000Z',
    },
  };
}

export default {
  file: 'mailRows.json',
  source: 'src/features/asks/services/mailRows.ts',
  functions: {
    buildMailRows: { call: callBuildMailRows, inEveryZone: true, cases },
  },
};
