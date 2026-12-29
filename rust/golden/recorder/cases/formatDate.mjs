import { differs, NOW } from './values.mjs';

const SECOND = 1000;
const MINUTE = 60 * SECOND;
const HOUR = 60 * MINUTE;
const DAY = 24 * HOUR;

const before = (ms, now = NOW) => new Date(Date.parse(now) - ms).toISOString();

/** Dates that are written out, chosen to fall on different days per zone. */
const DATES = {
  'two weeks ago': before(14 * DAY),
  'one digit in day and month': '2026-01-05T12:00:00.000Z',
  'one digit in the day only': '2026-10-09T12:00:00.000Z',
  'midnight in Warsaw in summer': '2026-06-30T22:00:00.000Z',
  'last moment of a day in New York': '2026-07-01T03:59:59.999Z',
  'new year in Warsaw only': '2025-12-31T23:30:00.000Z',
  'leap day': '2024-02-29T12:00:00.000Z',
  'last century': '1999-12-31T12:00:00.000Z',
  'the first moment': '1970-01-01T00:00:00.000Z',
};

const spec = (param, cases) => ({
  params: [param],
  inEveryZone: true,
  inEveryLocale: true,
  now: NOW,
  cases: Object.fromEntries(
    Object.entries({ ...cases, ...DATES }).map(([name, value]) => [
      name,
      typeof value === 'string' ? { [param]: value } : value,
    ]),
  ),
});

export default {
  file: 'formatDate.json',
  source: 'src/shared/services/formatDate.ts',
  functions: {
    formatRelativeDateCoarse: spec('iso', {
      now: before(0),
      'almost a day ago': before(DAY - 1),
      'a day ago': before(DAY),
      'almost two days ago': before(2 * DAY - 1),
      'two days ago': before(2 * DAY),
      'three days ago': before(3 * DAY),
      'almost a week ago': before(7 * DAY - 1),
      'a week ago': before(7 * DAY),
      'yesterday, but less than 24 hours ago': {
        now: '2026-12-28T06:00:00.000Z',
        iso: '2026-12-27T07:00:00.000Z',
      },
      'a day ago over the start of summer time': {
        now: '2026-03-29T22:30:00.000Z',
        iso: '2026-03-28T23:30:00.000Z',
      },
      'a moment ahead of the clock': differs(
        'A mail a second ahead of the clock was sent "-1d ago"',
        { iso: before(-SECOND) },
      ),
      'three days ahead of the clock': differs(
        'A mail ahead of the clock was sent "-3d ago"',
        { iso: before(-3 * DAY) },
      ),
    }),
    formatRelativeDateFine: spec('dateString', {
      now: before(0),
      'almost a minute ago': before(MINUTE - 1),
      'a minute ago': before(MINUTE),
      'five minutes ago': before(5 * MINUTE),
      'almost an hour ago': before(HOUR - 1),
      'an hour ago': before(HOUR),
      'three hours ago': before(3 * HOUR),
      'almost a day ago': before(DAY - 1),
      'a day ago': before(DAY),
      'two days ago': before(2 * DAY),
      'almost a week ago': before(7 * DAY - 1),
      'a week ago': before(7 * DAY),
      'ahead of the clock': before(-5 * MINUTE),
      'three days ahead of the clock': before(-3 * DAY),
    }),
    formatDuration: {
      params: ['ms'],
      cases: {
        zero: { ms: 0 },
        'almost a minute': { ms: MINUTE - 1 },
        'a minute': { ms: MINUTE },
        minutes: { ms: 45 * MINUTE },
        'almost an hour': { ms: HOUR - 1 },
        'an hour': { ms: HOUR },
        'hours and minutes': { ms: 5 * HOUR + 30 * MINUTE },
        'almost a day': { ms: DAY - 1 },
        'a day': { ms: DAY },
        'days and hours': { ms: 2 * DAY + 3 * HOUR },
        'days without the minutes': { ms: 100 * DAY + 59 * MINUTE },
      },
    },
  },
};
