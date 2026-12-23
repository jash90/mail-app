import Database from 'better-sqlite3';
import { migrationTags, runMigration } from './migratedDb';

const SEARCH_INDEX_MIGRATION = '0008_search_index_rowid';

const addThread = (db: Database.Database, id: string, subject: string) =>
  db
    .prepare(
      `INSERT INTO threads (id, account_id, provider_thread_id, subject, last_message_at, created_at, updated_at)
       VALUES (?, 'acc', ?, ?, '2026-01-01', '2026-01-01', '2026-01-01')`,
    )
    .run(id, id, subject);

const find = (db: Database.Database, query: string) =>
  db
    .prepare('SELECT thread_id FROM email_fts WHERE email_fts MATCH ?')
    .pluck()
    .all(query);

describe('database migrations', () => {
  let db: Database.Database;
  beforeEach(() => {
    db = new Database(':memory:');
  });
  afterEach(() => db.close());

  const migrateUpTo = (tag: string, skip: string[] = []) =>
    migrationTags
      .slice(0, migrationTags.indexOf(tag))
      .filter((t) => !skip.includes(t))
      .forEach((t) => runMigration(db, t));

  it('apply in order on an empty database (fresh install)', () => {
    for (const tag of migrationTags) {
      expect(() => runMigration(db, tag)).not.toThrow();
    }

    const tables = db
      .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
      .pluck()
      .all();
    expect(tables).toEqual(
      expect.arrayContaining(['threads', 'ai_token_usage', 'user_actions']),
    );
  });

  it('rebuilds the search index of an existing mailbox', () => {
    migrateUpTo(SEARCH_INDEX_MIGRATION);
    addThread(db, 'acc_1', 'Płatność za prąd');
    addThread(db, 'acc_2', 'Spotkanie');
    // An index left behind by the old code, with unrelated row IDs
    db.exec(
      "INSERT INTO email_fts (rowid, thread_id, subject) VALUES (99, 'acc_1', 'stary wpis')",
    );

    runMigration(db, SEARCH_INDEX_MIGRATION);

    expect(find(db, 'platnosc')).toEqual(['acc_1']);
    expect(find(db, 'spotkanie')).toEqual(['acc_2']);
    expect(find(db, 'stary')).toEqual([]);
  });

  it('creates the search index where an old install never got it', () => {
    migrateUpTo(SEARCH_INDEX_MIGRATION, ['0005_email_fts']);
    addThread(db, 'acc_1', 'Faktura');

    runMigration(db, SEARCH_INDEX_MIGRATION);

    expect(find(db, 'faktura')).toEqual(['acc_1']);
  });

  it('drops a thread from the index when it is deleted', () => {
    migrationTags.forEach((tag) => runMigration(db, tag));
    addThread(db, 'acc_1', 'Faktura');
    db.exec(
      'INSERT INTO email_fts (rowid, thread_id, subject) SELECT rowid, id, subject FROM threads',
    );

    db.exec("DELETE FROM threads WHERE id = 'acc_1'");

    expect(find(db, 'faktura')).toEqual([]);
  });
});
