import { sql, type SQL } from 'drizzle-orm';
import { chunk } from '@/src/shared/services/chunk';
import { db } from '../../client';

const CHUNK_SIZE = 500;

/** The tokenizer removes accents from every Polish letter except "ł". */
const fold = (text: SQL) => sql`replace(replace(${text}, 'ł', 'l'), 'Ł', 'L')`;

/**
 * Write index entries straight from the database. An entry shares its rowid with
 * its thread, so replacing or deleting it does not scan the whole index.
 */
function writeEntries(where: SQL): void {
  db.run(sql`
    INSERT OR REPLACE INTO email_fts(rowid, thread_id, subject, snippet, from_name, from_email, to_emails, label_names)
    SELECT
      t.rowid,
      t.id,
      ${fold(sql`t.subject`)},
      ${fold(sql`t.snippet`)},
      ${fold(sql`coalesce(tp.name, p.name, '')`)},
      coalesce(p.email, ''),
      coalesce((
        SELECT group_concat(DISTINCT r.email)
        FROM messages m JOIN message_recipients r ON r.message_id = m.id
        WHERE m.thread_id = t.id
      ), ''),
      ${fold(sql`coalesce((
        SELECT group_concat(l.name, ' ')
        FROM thread_labels tl JOIN labels l ON l.id = tl.label_id
        WHERE tl.thread_id = t.id
      ), '')`)}
    FROM threads t
    LEFT JOIN thread_participants tp ON tp.thread_id = t.id AND tp.position = 0
    LEFT JOIN participants p ON p.id = tp.participant_id
    WHERE ${where}
  `);
}

/** Bring the index up to date for the given threads. Called on every save. */
export function indexThreads(threadIds: string[]): void {
  try {
    for (const ids of chunk([...new Set(threadIds)], CHUNK_SIZE)) {
      writeEntries(
        sql`t.id IN (${sql.join(
          ids.map((id) => sql`${id}`),
          sql`, `,
        )})`,
      );
    }
  } catch (e) {
    // Losing a search entry must not lose the thread itself
    console.warn('[indexThreads] Search index update failed:', e);
  }
}

/** Rebuild the whole index. Only a safety net: saving keeps it up to date. */
export function rebuildFTSIndex(): void {
  db.run(sql`DELETE FROM email_fts`);
  writeEntries(sql`1 = 1`);
}
