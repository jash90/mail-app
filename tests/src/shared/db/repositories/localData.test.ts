import Database from 'better-sqlite3';
import { readFileSync } from 'fs';
import { join } from 'path';
import journal from '@/src/drizzle/meta/_journal.json';
import { clearLocalData } from '@/src/shared/db/repositories/localData';
import { expoDb } from '@/src/shared/db/client';

jest.mock('@/src/shared/db/client', () => ({
  expoDb: { execSync: jest.fn(), getFirstSync: jest.fn() },
}));

const MIGRATIONS_DIR = join(__dirname, '../../../../../src/drizzle');
const exec = expoDb.execSync as jest.Mock;

let sqlite: Database.Database;
const count = (table: string) =>
  sqlite.prepare(`SELECT COUNT(*) FROM ${table}`).pluck().get();

beforeEach(() => {
  sqlite = new Database(':memory:');
  for (const { tag } of journal.entries) {
    const file = readFileSync(join(MIGRATIONS_DIR, `${tag}.sql`), 'utf8');
    file.split('--> statement-breakpoint').forEach((s) => sqlite.exec(s));
  }
  exec.mockReset().mockImplementation((s: string) => sqlite.exec(s));
  (expoDb.getFirstSync as jest.Mock).mockImplementation((s: string) =>
    sqlite.prepare(s).get(),
  );

  const addThread = sqlite.prepare(
    `INSERT INTO threads (id, account_id, provider_thread_id, last_message_at, created_at, updated_at)
     VALUES (?, 'acc', ?, '2026-01-01', '2026-01-01', '2026-01-01')`,
  );
  const addToIndex = sqlite.prepare(
    `INSERT INTO email_fts (thread_id, subject) VALUES (?, 'Hello')`,
  );
  for (let i = 0; i < 50; i++) {
    addThread.run(`acc_${i}`, String(i));
    addToIndex.run(`acc_${i}`);
  }
});

afterEach(() => sqlite.close());

describe('clearLocalData', () => {
  it('removes threads together with their search index', () => {
    clearLocalData();

    expect(count('threads')).toBe(0);
    expect(count('email_fts')).toBe(0);
  });

  it('forgets which senders were read', () => {
    sqlite.exec(
      `INSERT INTO user_actions (account_id, contact_email, action_type, created_at)
       VALUES ('acc', 'ola@example.com', 'view', '2026-01-01')`,
    );

    clearLocalData();

    expect(count('user_actions')).toBe(0);
  });

  it('empties the search index before the threads', () => {
    // The delete trigger scans the whole index once per thread, so clearing a
    // full index thread by thread takes minutes on a large mailbox.
    clearLocalData();

    const sql = exec.mock.calls.map(([s]) => s).join('\n');
    expect(sql).toContain('DELETE FROM email_fts');
    expect(sql.indexOf('DELETE FROM email_fts')).toBeLessThan(
      sql.indexOf('DELETE FROM threads'),
    );
  });

  it('works on a database without the search index', () => {
    sqlite.exec('DROP TRIGGER trg_threads_fts_delete; DROP TABLE email_fts');

    expect(() => clearLocalData()).not.toThrow();
    expect(count('threads')).toBe(0);
  });

  it('rolls back and re-enables foreign keys when a statement fails', () => {
    sqlite.exec('DROP TABLE sync_state');

    expect(() => clearLocalData()).toThrow();
    expect(count('threads')).toBe(50);
    expect(sqlite.pragma('foreign_keys', { simple: true })).toBe(1);
  });
});
