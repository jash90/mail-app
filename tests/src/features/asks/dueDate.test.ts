import {
  formatDueDay,
  getDueBucket,
} from '@/src/features/asks/services/dueDate';

const now = new Date(2026, 11, 27, 23, 30); // Sunday, late in the evening

const bucket = (date: string | null, kind: 'deadline' | 'event' = 'deadline') =>
  getDueBucket({ date, kind }, now);

describe('getDueBucket', () => {
  it('counts days on the local calendar', () => {
    expect(bucket('2026-12-27')).toBe('today');
    expect(bucket('2026-12-28')).toBe('week');
    expect(bucket('2027-01-03')).toBe('week');
    expect(bucket('2027-01-04')).toBe('later');
  });

  it('keeps a missed deadline but not a past event', () => {
    expect(bucket('2026-12-26')).toBe('overdue');
    expect(bucket('2026-12-26', 'event')).toBeNull();
  });

  it('does not hide an ask without a date', () => {
    expect(bucket(null)).toBe('week');
  });
});

describe('formatDueDay', () => {
  it.each([
    ['2026-12-27', 'Today'],
    ['2026-12-28', 'Tomorrow'],
    ['2026-12-31', 'Thu'],
    ['2027-01-09', '9 Jan'],
    ['2026-12-23', '23 Dec'],
    [null, 'No date'],
  ])('shows %s as %s', (date, label) => {
    expect(formatDueDay(date, now)).toBe(label);
  });
});
