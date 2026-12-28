import type { Ask } from '@/src/shared/types/asks';

export type DueBucket = 'overdue' | 'today' | 'week' | 'later';

const DAY_MS = 86_400_000;

/** Days from the local day of `now` to a YYYY-MM-DD date. */
function daysUntil(date: string, now: Date): number {
  const today = Date.UTC(now.getFullYear(), now.getMonth(), now.getDate());
  return Math.round((Date.parse(`${date}T00:00:00Z`) - today) / DAY_MS);
}

/** Where an ask belongs today. An event that has passed needs nothing: null. */
export function getDueBucket(
  { date, kind }: Pick<Ask, 'date' | 'kind'>,
  now: Date,
): DueBucket | null {
  if (!date) return 'week';
  const days = daysUntil(date, now);
  if (days < 0) return kind === 'event' ? null : 'overdue';
  if (days === 0) return 'today';
  return days <= 7 ? 'week' : 'later';
}

/** A short day for the list, e.g. "Today", "Thu" or "9 Jan". */
export function formatDueDay(date: string | null, now: Date): string {
  if (!date) return 'No date';
  const days = daysUntil(date, now);
  if (days === 0) return 'Today';
  if (days === 1) return 'Tomorrow';

  const day = new Date(`${date}T00:00:00Z`);
  return days > 1 && days < 7
    ? day.toLocaleDateString('en-GB', { weekday: 'short', timeZone: 'UTC' })
    : day.toLocaleDateString('en-GB', {
        day: 'numeric',
        month: 'short',
        timeZone: 'UTC',
      });
}
