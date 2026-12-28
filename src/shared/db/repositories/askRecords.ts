import { chunk } from '@/src/shared/services/chunk';
import type { AskRecord, MatterOrder } from '@/src/shared/types/asks';
import { and, eq, inArray, like, sql } from 'drizzle-orm';
import { db } from '../client';
import { summaryCache } from '../schema';
import { CHUNK_SIZE } from './threads/hydration';

/** Records share the table with summaries, which use bare thread IDs as keys. */
export const ASK_KEY_PREFIX = 'ask:';

export function getAskRecords(threadIds: string[]): Map<string, AskRecord> {
  const records = new Map<string, AskRecord>();
  for (const batch of chunk(threadIds, CHUNK_SIZE)) {
    const rows = db
      .select({ key: summaryCache.key, json: summaryCache.summary })
      .from(summaryCache)
      .where(
        inArray(
          summaryCache.key,
          batch.map((id) => ASK_KEY_PREFIX + id),
        ),
      )
      .all();
    for (const { key, json } of rows) {
      records.set(
        key.slice(ASK_KEY_PREFIX.length),
        JSON.parse(json) as AskRecord,
      );
    }
  }
  return records;
}

const status = sql`json_extract(${summaryCache.summary}, '$.verdict.status')`;
const choice = sql`json_extract(${summaryCache.summary}, '$.choice')`;

/** Threads that ask for something the user has not settled, in all accounts. */
export function getOpenAskThreadIds(): string[] {
  return db
    .select({ key: summaryCache.key })
    .from(summaryCache)
    .where(
      and(
        like(summaryCache.key, `${ASK_KEY_PREFIX}%`),
        sql`(${choice} = 'added' or (${choice} is null and ${status} = 'ask'))`,
      ),
    )
    .all()
    .map(({ key }) => key.slice(ASK_KEY_PREFIX.length));
}

function saveUnder(key: string, value: AskRecord | MatterOrder): void {
  const summary = JSON.stringify(value);
  const createdAt = new Date().toISOString();
  db.insert(summaryCache)
    .values({ key, summary, createdAt })
    .onConflictDoUpdate({
      target: summaryCache.key,
      set: { summary, createdAt },
    })
    .run();
}

export const saveAskRecord = (threadId: string, record: AskRecord): void =>
  saveUnder(ASK_KEY_PREFIX + threadId, record);

const getOrderKey = (accountId: string) =>
  `${ASK_KEY_PREFIX}order:${accountId}`;

/** The last order the AI gave to the asks of an account. */
export function getMatterOrder(accountId: string): MatterOrder | null {
  const row = db
    .select({ json: summaryCache.summary })
    .from(summaryCache)
    .where(eq(summaryCache.key, getOrderKey(accountId)))
    .get();
  return row ? (JSON.parse(row.json) as MatterOrder) : null;
}

export const saveMatterOrder = (accountId: string, order: MatterOrder): void =>
  saveUnder(getOrderKey(accountId), order);
