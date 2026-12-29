// Pieces that several cases are built from.

/** Marks why the port answers something else than the TypeScript app. */
export const REASON = Symbol('reason');

export const differs = (reason, args) => ({ ...args, [REASON]: reason });

/** What UTF-8 looks like when it is read as Latin-1, `times` over. */
export const garbled = (text, times = 1) =>
  times === 0
    ? text
    : garbled(Buffer.from(text, 'utf-8').toString('latin1'), times - 1);

export const base64 = (text) => Buffer.from(text, 'utf-8').toString('base64');

export const base64Url = (text) =>
  Buffer.from(text, 'utf-8').toString('base64url');

/** `{ From: 'a@b' }` as the API lists headers. */
export const headers = (values) =>
  Object.entries(values).map(([name, value]) => ({ name, value }));

/** A MIME part as the Gmail API gives it. */
export const part = (mimeType, { data, body, ...rest } = {}) => ({
  partId: '',
  mimeType,
  filename: '',
  headers: [],
  body: body ?? { size: data?.length ?? 0, ...(data && { data }) },
  ...rest,
});

export const textPart = (text, rest) =>
  part('text/plain', { data: base64Url(text), ...rest });

export const htmlPart = (html, rest) =>
  part('text/html', { data: base64Url(html), ...rest });

export const NOW = '2026-12-28T08:00:00.000Z';

/** A Gmail message of two hours before `NOW`, unless `rest` says otherwise. */
export const message = (headerValues, rest = {}) => ({
  id: 'm1',
  threadId: 't1',
  labelIds: ['INBOX'],
  snippet: '',
  historyId: '1',
  internalDate: '1798437600000',
  sizeEstimate: 100,
  ...rest,
  payload: {
    ...part('text/plain'),
    ...rest.payload,
    headers: headers(headerValues),
  },
});
