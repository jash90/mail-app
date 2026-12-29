import { NOW } from './values.mjs';

/** Moments around midnight and around the change of the clocks in each zone. */
const MOMENTS = {
  noon: '2026-12-28T12:00:00.000Z',
  'before midnight in Warsaw': '2026-12-27T22:59:59.999Z',
  'midnight in Warsaw': '2026-12-27T23:00:00.000Z',
  'before midnight in London': '2026-12-27T23:59:59.999Z',
  'midnight in London': '2026-12-28T00:00:00.000Z',
  'before midnight in New York': '2026-12-28T04:59:59.999Z',
  'midnight in New York': '2026-12-28T05:00:00.000Z',
  'midnight in Warsaw in summer': '2026-07-04T22:00:00.000Z',
  'midnight in New York in summer': '2026-07-05T04:00:00.000Z',
  'before summer time in Warsaw': '2026-03-29T00:59:00.000Z',
  'start of summer time in Warsaw': '2026-03-29T01:00:00.000Z',
  'first half past two in Warsaw': '2026-10-25T00:30:00.000Z',
  'second half past two in Warsaw': '2026-10-25T01:30:00.000Z',
  'before summer time in New York': '2026-03-08T06:59:00.000Z',
  'start of summer time in New York': '2026-03-08T07:00:00.000Z',
  'first half past one in New York': '2026-11-01T05:30:00.000Z',
  'second half past one in New York': '2026-11-01T06:30:00.000Z',
  'new year in Warsaw only': '2025-12-31T23:30:00.000Z',
  'leap day': '2028-02-29T12:00:00.000Z',
  'the first moment': '1970-01-01T00:00:00.000Z',
};

const eachMoment = Object.fromEntries(
  Object.entries(MOMENTS).map(([name, date]) => [name, { date }]),
);

/** Every month and every day of the week at least once. */
const DAYS = [
  '2026-01-05',
  '2026-02-10',
  '2026-03-11',
  '2026-04-16',
  '2026-05-15',
  '2026-06-20',
  '2026-07-19',
  '2026-08-03',
  '2026-09-01',
  '2026-10-30',
  '2026-11-26',
  '2026-12-13',
];

export default {
  file: 'mailDay.json',
  source: 'src/features/asks/services/mailDay.ts',
  functions: {
    getDayKey: {
      call: (getDayKey, { date }) => getDayKey(new Date(date)),
      inEveryZone: true,
      cases: eachMoment,
    },
    formatMailTime: {
      call: (formatMailTime, { date }) => formatMailTime(new Date(date)),
      inEveryZone: true,
      cases: {
        ...eachMoment,
        'one digit in both': { date: '2026-12-28T08:05:59.999Z' },
      },
    },
    formatMailDay: {
      call: (formatMailDay, { date }) =>
        formatMailDay(new Date(date), new Date()),
      inEveryZone: true,
      now: NOW,
      cases: {
        ...eachMoment,
        ...Object.fromEntries(
          DAYS.map((day) => [`on ${day}`, { date: `${day}T12:00:00.000Z` }]),
        ),
        tomorrow: { date: '2026-12-29T12:00:00.000Z' },
        'next year': { date: '2027-01-02T12:00:00.000Z' },
        'last year': { date: '2025-12-31T12:00:00.000Z' },
        'leap day of another year': { date: '2024-02-29T12:00:00.000Z' },
        'yesterday in another year': {
          now: '2027-01-01T10:00:00.000Z',
          date: '2026-12-31T12:00:00.000Z',
        },
        'the day before yesterday in another year': {
          now: '2027-01-01T10:00:00.000Z',
          date: '2026-12-30T12:00:00.000Z',
        },
        'yesterday of 23 hours in Warsaw': {
          now: '2026-03-29T22:30:00.000Z',
          date: '2026-03-28T23:30:00.000Z',
        },
        'yesterday of 25 hours in Warsaw': {
          now: '2026-10-25T23:30:00.000Z',
          date: '2026-10-24T22:05:00.000Z',
        },
        'yesterday of 23 hours in New York': {
          now: '2026-03-09T04:30:00.000Z',
          date: '2026-03-08T05:30:00.000Z',
        },
        'yesterday of 25 hours in New York': {
          now: '2026-11-02T05:30:00.000Z',
          date: '2026-11-01T04:05:00.000Z',
        },
        'at a time that Warsaw did not have yesterday': {
          now: '2026-03-30T00:30:00.000Z',
          date: '2026-03-29T12:00:00.000Z',
        },
        'at a time that New York did not have yesterday': {
          now: '2026-03-09T06:30:00.000Z',
          date: '2026-03-08T12:00:00.000Z',
        },
      },
    },
  },
};
