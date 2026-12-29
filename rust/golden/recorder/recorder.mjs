// Runs the cases against the original functions.
import { readdir } from 'node:fs/promises';
import { load, ROOT } from './app.mjs';
import address from './cases/address.mjs';
import batch from './cases/batch.mjs';
import emailHtml from './cases/emailHtml.mjs';
import encoding from './cases/encoding.mjs';
import formatDate from './cases/formatDate.mjs';
import mailDay from './cases/mailDay.mjs';
import mailRows from './cases/mailRows.mjs';
import messages from './cases/messages.mjs';
import mime from './cases/mime.mjs';
import participantUtils from './cases/participantUtils.mjs';
import sender from './cases/sender.mjs';
import summary from './cases/summary.mjs';
import text from './cases/text.mjs';
import transform from './cases/transform.mjs';
import { REASON } from './cases/values.mjs';
import { at } from './clock.mjs';
import { toRecorded } from './format.mjs';

/** The first one also records what does not depend on the time zone. */
export const ZONES = ['Europe/Warsaw', 'UTC', 'America/New_York'];
const LOCALES = ['en-US', 'en-GB', 'pl-PL', 'de-DE'];

const HELPERS = 'src/features/gmail/helpers';
const GROUPS = [
  address,
  batch,
  emailHtml,
  encoding,
  formatDate,
  mailDay,
  mailRows,
  messages,
  mime,
  participantUtils,
  sender,
  summary,
  text,
  transform,
];

export async function recordZone(zone) {
  const actual = Intl.DateTimeFormat().resolvedOptions().timeZone;
  if (actual !== zone) throw new Error(`Runs in ${actual}, not in ${zone}`);
  await expectEveryHelper();

  const parts = [];
  for (const { file, source, functions, leftOut = [] } of GROUPS) {
    const module = await load(source);
    expectEveryFunction(source, module, [
      ...Object.keys(functions),
      ...leftOut,
    ]);
    for (const [name, spec] of Object.entries(functions)) {
      if (!spec.inEveryZone && zone !== ZONES[0]) continue;
      const cases = await recordCases(module[name], spec, zone);
      parts.push({ file, source, name, cases });
    }
  }
  return parts;
}

async function recordCases(original, spec, zone) {
  const { params, call, inEveryZone, inEveryLocale } = spec;
  const run = call ?? ((fn, args) => fn(...params.map((param) => args[param])));
  // Dates in local time only exist once the zone is known
  const cases = typeof spec.cases === 'function' ? spec.cases() : spec.cases;

  const recorded = [];
  for (const [
    name,
    { now = spec.now, [REASON]: difference, ...args },
  ] of Object.entries(cases)) {
    for (const locale of inEveryLocale ? LOCALES : [undefined]) {
      const outcome = await at({ now, locale }, async () => {
        try {
          return { result: toRecorded(await run(original, args)) };
        } catch (error) {
          return { throws: error.name };
        }
      });
      recorded.push({
        name,
        ...(inEveryZone && { zone }),
        ...(locale && { locale }),
        ...(now && { now }),
        args,
        ...outcome,
        ...(difference && { difference }),
      });
    }
  }
  return recorded;
}

/** A new helper file or function has to be recorded or left out on purpose. */
async function expectEveryHelper() {
  for (const name of await readdir(`${ROOT}${HELPERS}`)) {
    const path = `${HELPERS}/${name}`;
    if (name !== 'index.ts' && !GROUPS.some(({ source }) => source === path))
      throw new Error(`${path} has no cases`);
  }
}

function expectEveryFunction(source, module, known) {
  const exported = Object.keys(module).filter(
    (name) => typeof module[name] === 'function',
  );
  const missing = exported.filter((name) => !known.includes(name));
  const gone = known.filter((name) => !exported.includes(name));
  if (missing.length > 0 || gone.length > 0)
    throw new Error(
      `${source}: no cases for [${missing}], no function [${gone}]`,
    );
}
