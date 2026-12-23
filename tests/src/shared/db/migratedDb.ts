import Database from 'better-sqlite3';
import { drizzle } from 'drizzle-orm/better-sqlite3';
import { readFileSync } from 'fs';
import { join } from 'path';
import journal from '@/src/drizzle/meta/_journal.json';
import * as schema from '@/src/shared/db/schema';

const MIGRATIONS_DIR = join(__dirname, '../../../../src/drizzle');

export const migrationTags = journal.entries.map(({ tag }) => tag);

export function runMigration(sqlite: Database.Database, tag: string) {
  const sql = readFileSync(join(MIGRATIONS_DIR, `${tag}.sql`), 'utf8');
  for (const statement of sql.split('--> statement-breakpoint')) {
    sqlite.exec(statement);
  }
}

/** In-memory database built by the real migrations, including the search index. */
export function createMigratedDb() {
  const sqlite = new Database(':memory:');
  sqlite.pragma('foreign_keys = ON');
  migrationTags.forEach((tag) => runMigration(sqlite, tag));
  return { db: drizzle(sqlite, { schema }), expoDb: sqlite };
}
