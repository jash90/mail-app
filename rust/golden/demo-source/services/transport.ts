import { GMAIL_API } from '@/src/shared/config/constants';
import { ADDRESS_BOOK } from '../fixtures';
import type { DemoMailbox, DemoMessageFormat } from './mailbox';
import { normalizeForSearch } from './text';

/** Same signature as `GoogleApiTransport` in features/gmail (kept structural to avoid a runtime import). */
export type DemoGoogleApiTransport = (
  url: string,
  options: RequestInit,
) => Promise<Response>;

interface HandlerResult {
  status: number;
  body: unknown;
}

const GMAIL_USER_PATH = '/gmail/v1/users/me';
const PEOPLE_SEARCH_URL =
  'https://people.googleapis.com/v1/people:searchContacts';
const BATCH_RESPONSE_BOUNDARY = 'batch_demo_response';

const ok = (body: unknown): HandlerResult => ({ status: 200, body });
const notFound = (what: string): HandlerResult => ({
  status: 404,
  body: { error: { code: 404, message: `${what} not found in demo mailbox` } },
});

/** Parse a query string without relying on URL/URLSearchParams parsing (incomplete in React Native). */
export function parseQueryString(query: string): Map<string, string[]> {
  const params = new Map<string, string[]>();
  for (const pair of query.split('&')) {
    if (!pair) continue;
    const [rawKey = '', rawValue = ''] = pair.split('=');
    const decode = (s: string) => decodeURIComponent(s.replace(/\+/g, ' '));
    const key = decode(rawKey);
    params.set(key, [...(params.get(key) ?? []), decode(rawValue)]);
  }
  return params;
}

function parseJsonBody(body: RequestInit['body']): Record<string, unknown> {
  if (typeof body !== 'string' || body === '') return {};
  try {
    return JSON.parse(body) as Record<string, unknown>;
  } catch {
    return {};
  }
}

const asStringArray = (value: unknown): string[] =>
  Array.isArray(value)
    ? value.filter((v): v is string => typeof v === 'string')
    : [];

function asFormat(value: string | undefined): DemoMessageFormat {
  return value === 'metadata' || value === 'minimal' ? value : 'full';
}

/** Handle one Gmail REST call. `path` is relative to `/gmail/v1/users/me`, query string included. */
export function handleGmailRequest(
  mailbox: DemoMailbox,
  method: string,
  pathWithQuery: string,
  body?: RequestInit['body'],
): HandlerResult {
  const [path = '', query = ''] = pathWithQuery.split('?');
  const params = parseQueryString(query);
  const param = (name: string) => params.get(name)?.[0];
  const segments = path.split('/').filter(Boolean);
  const [resource, id, action] = segments;
  const verb = method.toUpperCase();

  if (resource === 'profile') return ok(mailbox.profile());

  if (resource === 'history') {
    return ok({ history: [], historyId: mailbox.historyId });
  }

  if (resource === 'labels') {
    if (!id) return ok({ labels: mailbox.listLabels() });
    const label = mailbox.getLabel(id);
    return label ? ok(label) : notFound(`Label ${id}`);
  }

  if (resource === 'threads') {
    if (!id) {
      return ok(
        mailbox.listThreads({
          labelIds: params.get('labelIds'),
          q: param('q'),
          maxResults: param('maxResults')
            ? Number(param('maxResults'))
            : undefined,
          pageToken: param('pageToken'),
        }),
      );
    }
    if (verb === 'DELETE') {
      return mailbox.deleteThread(id) ? ok({}) : notFound(`Thread ${id}`);
    }
    if (action === 'modify') {
      const json = parseJsonBody(body);
      const thread = mailbox.modifyThread(
        id,
        asStringArray(json.addLabelIds),
        asStringArray(json.removeLabelIds),
      );
      return thread ? ok(thread) : notFound(`Thread ${id}`);
    }
    if (action === 'trash' || action === 'untrash') {
      const thread =
        action === 'trash'
          ? mailbox.modifyThread(id, ['TRASH'], ['INBOX'])
          : mailbox.modifyThread(id, ['INBOX'], ['TRASH']);
      return thread ? ok(thread) : notFound(`Thread ${id}`);
    }
    const thread = mailbox.getThread(id, asFormat(param('format')));
    return thread ? ok(thread) : notFound(`Thread ${id}`);
  }

  if (resource === 'messages') {
    if (id === 'send' && verb === 'POST') {
      const json = parseJsonBody(body);
      if (typeof json.raw !== 'string') {
        return {
          status: 400,
          body: { error: { code: 400, message: 'Missing raw' } },
        };
      }
      return ok(
        mailbox.send(
          json.raw,
          typeof json.threadId === 'string' ? json.threadId : undefined,
        ),
      );
    }
    if (id && action === 'modify') {
      const json = parseJsonBody(body);
      const message = mailbox.modifyMessage(
        id,
        asStringArray(json.addLabelIds),
        asStringArray(json.removeLabelIds),
      );
      return message ? ok(message) : notFound(`Message ${id}`);
    }
    if (id) {
      const message = mailbox.getMessage(id, asFormat(param('format')));
      return message ? ok(message) : notFound(`Message ${id}`);
    }
  }

  return notFound(`Endpoint ${verb} ${path}`);
}

/** Answer a Gmail batch request (multipart/mixed of `GET /gmail/v1/users/me/...` calls). */
export function handleGmailBatch(
  mailbox: DemoMailbox,
  body: RequestInit['body'],
): string {
  const requestText = typeof body === 'string' ? body : '';
  const partRe =
    /Content-ID:\s*<([^>]*)>[\s\S]*?(GET|POST|DELETE)\s+(\S+)\s+HTTP\/1\.1/gi;
  const parts: string[] = [];

  for (const match of requestText.matchAll(partRe)) {
    const [, contentId = '', method = 'GET', target = ''] = match;
    const relative = target.startsWith(GMAIL_USER_PATH)
      ? target.slice(GMAIL_USER_PATH.length)
      : target;
    const result = handleGmailRequest(mailbox, method, relative);
    parts.push(
      `--${BATCH_RESPONSE_BOUNDARY}\r\n` +
        'Content-Type: application/http\r\n' +
        `Content-ID: <response-${contentId}>\r\n\r\n` +
        `HTTP/1.1 ${result.status} ${result.status === 200 ? 'OK' : 'Not Found'}\r\n` +
        'Content-Type: application/json; charset=UTF-8\r\n\r\n' +
        `${JSON.stringify(result.body)}\r\n`,
    );
  }
  return `${parts.join('')}--${BATCH_RESPONSE_BOUNDARY}--`;
}

function searchAddressBook(query: string) {
  const needle = normalizeForSearch(query);
  return {
    results: ADDRESS_BOOK.filter(
      (c) =>
        normalizeForSearch(c.name).includes(needle) ||
        normalizeForSearch(c.email).includes(needle),
    ).map((c) => ({
      person: {
        names: [{ displayName: c.name }],
        emailAddresses: [{ value: c.email }],
      },
    })),
  };
}

const jsonResponse = ({ status, body }: HandlerResult) =>
  new Response(JSON.stringify(body), {
    status,
    headers: { 'Content-Type': 'application/json; charset=UTF-8' },
  });

/**
 * Network replacement for every Google API call the app makes (Gmail REST, Gmail batch,
 * People search). Nothing leaves the device; data comes from the fictional demo mailbox.
 */
export function createDemoGoogleApiTransport(
  mailbox: DemoMailbox,
  { latencyMs = 0 }: { latencyMs?: number } = {},
): DemoGoogleApiTransport {
  return async (url, options) => {
    if (latencyMs > 0) await new Promise((r) => setTimeout(r, latencyMs));
    const method = options.method ?? 'GET';

    if (url.startsWith(GMAIL_API.batchUrl)) {
      return new Response(handleGmailBatch(mailbox, options.body), {
        status: 200,
        headers: {
          'Content-Type': `multipart/mixed; boundary=${BATCH_RESPONSE_BOUNDARY}`,
        },
      });
    }

    if (url.startsWith(GMAIL_API.baseUrl)) {
      return jsonResponse(
        handleGmailRequest(
          mailbox,
          method,
          url.slice(GMAIL_API.baseUrl.length),
          options.body,
        ),
      );
    }

    if (url.startsWith(PEOPLE_SEARCH_URL)) {
      const query =
        parseQueryString(url.split('?')[1] ?? '').get('query')?.[0] ?? '';
      return jsonResponse(ok(searchAddressBook(query)));
    }

    return jsonResponse(notFound(`URL ${url}`));
  };
}
