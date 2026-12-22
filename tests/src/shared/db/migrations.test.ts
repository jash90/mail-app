import Database from 'better-sqlite3';
import { readFileSync } from 'fs';
import { join } from 'path';
import journal from '@/src/drizzle/meta/_journal.json';

const MIGRATIONS_DIR = join(__dirname, '../../../../src/drizzle');

function runMigration(db: Database.Database, tag: string) {
  const sql = readFileSync(join(MIGRATIONS_DIR, `${tag}.sql`), 'utf8');
  for (const statement of sql.split('--> statement-breakpoint')) {
    db.exec(statement);
  }
}

describe('database migrations', () => {
  it('apply in order on an empty database (fresh install)', () => {
    const db = new Database(':memory:');

    for (const { tag } of journal.entries) {
      expect(() => runMigration(db, tag)).not.toThrow();
    }

    const tables = db
      .prepare("SELECT name FROM sqlite_master WHERE type = 'table'")
      .pluck()
      .all();
    expect(tables).toEqual(
      expect.arrayContaining(['threads', 'ai_token_usage', 'user_actions']),
    );
    db.close();
  });
});
