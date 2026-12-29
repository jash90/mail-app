import type { GmailMessage } from '@/src/features/gmail';
import type { DemoMessageFixture } from '../types';
import { base64UrlEncodeUtf8 } from './text';

export type GmailPayload = GmailMessage['payload'];

const MINUTE_MS = 60_000;

export const hexId = (prefix: string, n: number) =>
  `${prefix}${n.toString(16).padStart(8, '0')}`;

/** Fixture day offset + HH:MM → epoch ms in local time. */
export function fixtureTimestamp(
  now: number,
  daysAgo: number,
  at: string,
): number {
  const [hours = 0, minutes = 0] = at.split(':').map(Number);
  const date = new Date(now);
  date.setDate(date.getDate() - daysAgo);
  date.setHours(hours, minutes, 0, 0);
  return date.getTime();
}

/** Keep messages in the past and strictly ascending within a thread. */
export function threadTimestamps(now: number, messages: DemoMessageFixture[]) {
  const stamps = messages.map((m) => fixtureTimestamp(now, m.daysAgo, m.at));
  let limit = now - 2 * MINUTE_MS;
  for (let i = stamps.length - 1; i >= 0; i--) {
    stamps[i] = Math.min(stamps[i]!, limit);
    limit = stamps[i]! - 3 * MINUTE_MS;
  }
  return stamps;
}

export function header(name: string, value: string) {
  return { name, value };
}

export function buildPayload(
  messageId: string,
  headers: GmailPayload['headers'],
  text: string,
  html: string,
  fixture: Pick<DemoMessageFixture, 'attachments'>,
): GmailPayload {
  const textPart: GmailPayload = {
    partId: '0.0',
    mimeType: 'text/plain',
    filename: '',
    headers: [header('Content-Type', 'text/plain; charset="UTF-8"')],
    body: { size: text.length, data: base64UrlEncodeUtf8(text) },
  };
  const htmlPart: GmailPayload = {
    partId: '0.1',
    mimeType: 'text/html',
    filename: '',
    headers: [header('Content-Type', 'text/html; charset="UTF-8"')],
    body: { size: html.length, data: base64UrlEncodeUtf8(html) },
  };
  const alternative: GmailPayload = {
    partId: '0',
    mimeType: 'multipart/alternative',
    filename: '',
    headers: [],
    body: { size: 0 },
    parts: [textPart, htmlPart],
  };
  const attachments = (fixture.attachments ?? []).map(
    (a, i): GmailPayload => ({
      partId: String(i + 1),
      mimeType: a.mimeType,
      filename: a.filename,
      headers: [
        header('Content-Type', `${a.mimeType}; name="${a.filename}"`),
        header('Content-Disposition', `attachment; filename="${a.filename}"`),
      ],
      body: { size: a.size, attachmentId: `att_${messageId}_${i + 1}` },
    }),
  );

  return {
    partId: '',
    mimeType: attachments.length ? 'multipart/mixed' : 'multipart/alternative',
    filename: '',
    headers,
    body: { size: 0 },
    parts: attachments.length
      ? [alternative, ...attachments]
      : alternative.parts,
  };
}
