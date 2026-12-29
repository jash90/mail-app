// Holds the clock and the locale still while a case is recorded.

const SystemDate = Date;
let moment = null;

/** Runs `action` as if it was `now` on a device with this locale. */
export async function at({ now, locale }, action) {
  const own = { now: now && SystemDate.parse(now), locale, problem: null };
  moment = own;
  try {
    const outcome = await action();
    // The app may have caught it, or it would be recorded as an answer
    if (own.problem) throw own.problem;
    return outcome;
  } finally {
    moment = null;
  }
}

/** What the case says about `field`, which it has to when it matters. */
function read(field) {
  if (!moment[field]) {
    moment.problem = new Error(`This case needs \`${field}\``);
    throw moment.problem;
  }
  return moment[field];
}

const currentTime = () => (moment ? read('now') : SystemDate.now());

globalThis.Date = class extends SystemDate {
  constructor(...args) {
    super(...(args.length > 0 ? args : [currentTime()]));
  }

  static now() {
    return currentTime();
  }

  // Bun always takes en-US when no locale is given
  toLocaleDateString(locales, options) {
    return super.toLocaleDateString(locales ?? read('locale'), options);
  }
};
