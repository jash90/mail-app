import type { SenderReading } from '@/src/shared/db/repositories/stats/senderReading';
import { getCorrespondent } from '@/src/shared/services/participantUtils';
import type { EmailThread } from '@/src/shared/types';

/** From a full-width card down to a quarter of a row. */
export type TileSize = 'hero' | 'wide' | 'compact' | 'medium' | 'small';

/** Used for senders without history, e.g. the first mail from someone new. */
export const DEFAULT_TILE_SIZE: TileSize = 'medium';

/**
 * A size needs both: the share of a sender's mail that gets read, and a place
 * among all senders. Without the second, someone who reads everything would see
 * only the biggest tiles.
 */
const SIZE_RULES: { size: TileSize; minShare: number; topShare: number }[] = [
  { size: 'hero', minShare: 0.85, topShare: 0.05 },
  { size: 'wide', minShare: 0.7, topShare: 0.15 },
  { size: 'compact', minShare: 0.55, topShare: 0.3 },
  { size: 'medium', minShare: 0.35, topShare: 0.6 },
];

/** Imaginary half-read threads, so one message does not decide the size. */
const PRIOR = 4;

const readShare = ({ read, total, views }: SenderReading) =>
  (read + views + PRIOR / 2) / (total + views + PRIOR);

/**
 * A thread the user started is sized by the person who replied. Until someone
 * does, participants hold only the user, and the tile stays medium.
 */
export function getThreadTileSize(
  thread: EmailThread,
  sizes: Map<string, TileSize> | undefined,
  userEmail: string,
): TileSize {
  const sender = getCorrespondent(thread.participants, userEmail);
  return (
    (sender && sizes?.get(sender.email.toLowerCase())) || DEFAULT_TILE_SIZE
  );
}

/** Tile size per sender: the more of their mail you read, the bigger it is. */
export function getTileSizes(
  reading: Map<string, SenderReading>,
): Map<string, TileSize> {
  const ranked = [...reading]
    .map(([email, stats]) => {
      const share = readShare(stats);
      return {
        email,
        share,
        isNew: stats.total < PRIOR,
        // Reading 30 of 40 threads says more than reading 3 of 4
        score: share * Math.log2(1 + stats.read + stats.views),
      };
    })
    .sort((a, b) => b.score - a.score || a.email.localeCompare(b.email));

  return new Map(
    ranked.map(({ email, share, isNew }, index) => {
      if (isNew) return [email, DEFAULT_TILE_SIZE];
      const place = index / ranked.length;
      const rule = SIZE_RULES.find(
        ({ minShare, topShare }) => share >= minShare && place < topShare,
      );
      return [email, rule?.size ?? 'small'];
    }),
  );
}
