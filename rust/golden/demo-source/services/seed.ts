import type { DemoMailbox } from './mailbox';

/**
 * Real Gmail feature functions, injected by the app layer (keeps demo → gmail type-only).
 * They run against the demo transport, so seeding exercises the normal sync/parse/store code.
 */
export interface DemoSeedDeps {
  performFullSync: (accountId: string) => Promise<unknown>;
  syncLabelThreads: (accountId: string, labelIds: string[]) => Promise<unknown>;
  getThreadMessages: (
    accountId: string,
    providerThreadId: string,
  ) => Promise<unknown>;
}

const SEED_LABELS = [
  'SENT',
  'STARRED',
  'Label_work',
  'Label_bills',
  'Label_travel',
];

/**
 * Fill the (in-memory) SQLite cache with the whole demo mailbox: thread rows for every
 * folder plus full messages. Statistics, contact tiers and thread views read the `messages`
 * table, which normal sync only fills for threads older than 24h — so without this the
 * freshly synced demo mailbox would show empty statistics.
 */
export async function seedDemoCache(
  accountId: string,
  mailbox: DemoMailbox,
  deps: DemoSeedDeps,
): Promise<void> {
  await deps.performFullSync(accountId);
  for (const label of SEED_LABELS) {
    await deps.syncLabelThreads(accountId, [label]);
  }

  const ids = new Set(
    ['INBOX', ...SEED_LABELS].flatMap((label) =>
      mailbox
        .listThreads({ labelIds: [label], maxResults: 500 })
        .threads.map((t) => t.id),
    ),
  );
  for (const id of ids) {
    await deps.getThreadMessages(accountId, id);
  }
}
