// Writes recorded values as JSON with one case per line.

/** Characters that are invisible or look like something else. */
const HIDDEN =
  /[\u007f-\u00a0\u00ad\u061c\u1680\u180e\u2000-\u200f\u2028-\u202f\u205f-\u206f\u3000\ufeff]/g;

const toJson = (value) =>
  JSON.stringify(value).replace(
    HIDDEN,
    (c) => `\\u${c.charCodeAt(0).toString(16).padStart(4, '0')}`,
  );

const lines = (values) => values.map((value) => `\n${toJson(value)}`).join(',');

export function formatRecording({ source, functions }) {
  const recorded = Object.entries(functions).map(
    ([name, cases]) => `\n${toJson(name)}: [${lines(cases)}\n]`,
  );
  return `{\n"source": ${toJson(source)},\n"functions": {${recorded}\n}\n}\n`;
}

export function formatDemoMailbox({ labels, threads, sentAt, ...rest }) {
  const head = Object.entries(rest).map(
    ([key, value]) => `"${key}": ${toJson(value)},\n`,
  );
  const times = Object.entries(sentAt).map(
    ([id, time]) => `\n${toJson(id)}: ${toJson(time)}`,
  );
  return (
    `{\n${head.join('')}"labels": [${lines(labels)}\n],\n` +
    `"threads": [${lines(threads)}\n],\n"sentAt": {${times}\n}\n}\n`
  );
}

/**
 * JSON has no `undefined`, and Rust cannot read a string that holds half of a
 * surrogate pair, so that is written as its UTF-16 code units.
 */
export function toRecorded(value) {
  if (value === undefined) return null;
  if (typeof value === 'string')
    return value.isWellFormed()
      ? value
      : { utf16: value.split('').map((unit) => unit.charCodeAt(0)) };
  if (Array.isArray(value)) return value.map(toRecorded);
  if (value === null || typeof value !== 'object') return value;
  return Object.fromEntries(
    Object.entries(value)
      .filter(([, field]) => field !== undefined)
      .map(([key, field]) => [key, toRecorded(field)]),
  );
}
