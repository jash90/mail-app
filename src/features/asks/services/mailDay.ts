const pad = (value: number) => String(value).padStart(2, '0');

/** The local day as YYYY-MM-DD. */
export const getDayKey = (date: Date): string =>
  `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;

/** The heading of a day in the list, e.g. "Today" or "Sat 26 Dec". */
export function formatMailDay(date: Date, now: Date): string {
  const yesterday = new Date(now);
  yesterday.setDate(now.getDate() - 1);
  if (getDayKey(date) === getDayKey(now)) return 'Today';
  if (getDayKey(date) === getDayKey(yesterday)) return 'Yesterday';

  const isThisYear = date.getFullYear() === now.getFullYear();
  return date
    .toLocaleDateString('en-GB', {
      weekday: 'short',
      day: 'numeric',
      month: 'short',
      ...(!isThisYear && { year: 'numeric' }),
    })
    .replace(',', '');
}

export const formatMailTime = (date: Date): string =>
  `${pad(date.getHours())}:${pad(date.getMinutes())}`;
