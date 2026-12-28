import { getProvider } from '@/src/features/ai';
import {
  getMatterOrder,
  saveMatterOrder,
} from '@/src/shared/db/repositories/askRecords';
import { AIProviderError } from '@/src/shared/services/errors';
import type { EmailThread } from '@/src/shared/types';
import type { MatterOrder } from '@/src/shared/types/asks';
import type { AskItem } from './askSections';
import { getDayKey } from './mailDay';
import { parseMatters } from './matterParser';
import { buildMatterMessages } from './matterPrompt';

const versionOf = ({ id, last_message_at }: EmailThread) =>
  `${id}:${last_message_at}`;

/** Changes when the asks have to be put in order again. */
export const getOrderSignature = (
  items: AskItem[],
  proofs: EmailThread[],
  now: Date,
): string =>
  [
    getDayKey(now),
    ...[...items.map(({ thread }) => thread), ...proofs].map(versionOf).sort(),
  ].join('|');

/** An order covers the day it was made on, also after some asks are done. */
const covers = (order: MatterOrder, threads: EmailThread[], now: Date) =>
  order.day === getDayKey(now) &&
  threads.every((thread) => order.seen.includes(versionOf(thread)));

/** The order of the asks for today, from the AI only when something is new. */
export async function orderMatters(
  accountId: string,
  items: AskItem[],
  proofs: EmailThread[],
  now: Date,
  signal: AbortSignal,
): Promise<MatterOrder> {
  const threads = items.map(({ thread }) => thread);
  const shown = [...threads, ...proofs];
  const saved = getMatterOrder(accountId);
  if (saved && covers(saved, shown, now)) return saved;

  const answer = await getProvider().generate(
    buildMatterMessages(items, proofs, now),
    signal,
    'asks',
  );
  const matters = parseMatters(answer, threads, proofs);
  if (!matters) {
    throw new AIProviderError(
      'UNREADABLE_ANSWER',
      'The answer of the AI could not be read',
    );
  }

  const order = { day: getDayKey(now), seen: shown.map(versionOf), matters };
  saveMatterOrder(accountId, order);
  return order;
}
