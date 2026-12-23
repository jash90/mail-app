import { expoDb } from '../client';

const TABLES = [
  'ai_token_usage',
  'user_actions',
  'summary_cache',
  'attachments',
  'message_recipients',
  'thread_labels',
  'thread_participants',
  'messages',
  'threads',
  'participants',
  'labels',
  'sync_state',
];

const hasSearchIndex = () =>
  !!expoDb.getFirstSync(
    "SELECT 1 AS found FROM sqlite_master WHERE name = 'email_fts'",
  );

/** Destructive: clears all local database tables. Used only on logout/delete. */
export function clearLocalData(): void {
  // Deleting a thread fires a trigger that scans the whole search index, so the
  // index has to be emptied first. Otherwise a large mailbox takes minutes.
  const tables = hasSearchIndex() ? ['email_fts', ...TABLES] : TABLES;

  try {
    expoDb.execSync('PRAGMA foreign_keys = OFF');
    expoDb.execSync('BEGIN');
    expoDb.execSync(tables.map((t) => `DELETE FROM ${t};`).join('\n'));
    expoDb.execSync('COMMIT');
  } catch (error) {
    expoDb.execSync('ROLLBACK');
    throw error;
  } finally {
    expoDb.execSync('PRAGMA foreign_keys = ON');
  }
}
