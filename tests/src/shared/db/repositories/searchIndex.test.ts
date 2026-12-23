jest.mock('@/src/shared/db/client', () =>
  require('../migratedDb').createMigratedDb(),
);

import { expoDb } from '@/src/shared/db/client';
import { upsertLabels } from '@/src/shared/db/repositories/labels';
import {
  upsertMessages,
  upsertStatMessages,
} from '@/src/shared/db/repositories/messages';
import {
  rebuildFTSIndex,
  searchFTS,
} from '@/src/shared/db/repositories/search';
import { upsertThreads } from '@/src/shared/db/repositories/threads';
import type { EmailMessage, EmailThread } from '@/src/shared/types';

const now = '2026-01-01T00:00:00.000Z';

const thread = (id: string, over: Partial<EmailThread> = {}): EmailThread => ({
  id: `acc_${id}`,
  account_id: 'acc',
  provider_thread_id: id,
  subject: `Subject ${id}`,
  snippet: '',
  participants: [{ email: 'ola@example.com', name: 'Ola Łąka' }],
  last_message_at: now,
  message_count: 1,
  is_read: true,
  is_starred: false,
  is_archived: false,
  is_trashed: false,
  label_ids: ['INBOX'],
  created_at: now,
  updated_at: now,
  ...over,
});

const found = (query: string) => searchFTS(query).map((r) => r.threadId);

beforeEach(() => {
  (expoDb as unknown as { exec: (sql: string) => void }).exec(
    'DELETE FROM threads; DELETE FROM email_fts;',
  );
});

describe('search index', () => {
  it('finds a thread as soon as it is saved', () => {
    upsertThreads([thread('t1', { subject: 'Zaproszenie na urodziny' })]);

    expect(found('urodziny')).toEqual(['acc_t1']);
  });

  it('finds senders who share an address by their own names', () => {
    const from = (name: string) => ({
      participants: [{ email: 'notifications@example.com', name }],
    });
    upsertThreads([
      thread('t1', from('Reviewer')),
      thread('t2', from('Builder')),
    ]);

    expect(found('Reviewer')).toEqual(['acc_t1']);
    expect(found('Builder')).toEqual(['acc_t2']);

    rebuildFTSIndex();
    expect(found('Reviewer')).toEqual(['acc_t1']);
  });

  it('replaces the entry when a thread changes', () => {
    upsertThreads([thread('t1', { snippet: 'pierwsza wersja' })]);
    upsertThreads([thread('t1', { snippet: 'druga odpowiedź' })]);

    expect(found('pierwsza')).toEqual([]);
    expect(found('odpowiedz')).toEqual(['acc_t1']);
  });

  it.each([
    ['platnosc', 'Płatność za prąd'],
    ['płatność', 'Platnosc za prad'],
    ['LODZ', 'Wycieczka do Łodzi'],
    ['zolw', 'Żółw'],
  ])('ignores Polish accents: %s finds "%s"', (query, subject) => {
    upsertThreads([thread('t1', { subject })]);

    expect(found(query)).toEqual(['acc_t1']);
  });

  it('finds threads by sender', () => {
    upsertThreads([thread('t1')]);

    expect(found('laka')).toEqual(['acc_t1']);
    expect(found('ola@example.com')).toEqual(['acc_t1']);
  });

  it('finds threads by recipient once messages are saved', () => {
    upsertThreads([thread('t1')]);
    upsertMessages([
      {
        id: 'acc_m1',
        account_id: 'acc',
        provider_message_id: 'm1',
        thread_id: 'acc_t1',
        provider_thread_id: 't1',
        subject: '',
        snippet: '',
        from: { email: 'me@example.com', name: null },
        to: [{ email: 'marek@firma.pl', name: null }],
        cc: [],
        bcc: [],
        reply_to: null,
        body: { text: '', html: '' },
        attachments: [],
        headers: { message_id: 'x' },
        created_at: now,
        updated_at: now,
      } as unknown as EmailMessage,
    ]);

    expect(found('marek@firma.pl')).toEqual(['acc_t1']);
  });

  it('finds threads by a recipient known only from statistics', () => {
    upsertThreads([thread('t1')]);
    upsertStatMessages('acc', 'acc_t1', 't1', [
      {
        id: 's1',
        from: 'me@example.com',
        to: ['kasia@firma.pl'],
        cc: [],
        bcc: [],
        date: Date.parse(now),
      },
    ]);

    expect(found('kasia@firma.pl')).toEqual(['acc_t1']);
  });

  it('follows the name of a label', () => {
    const label = (name: string) => ({
      id: 'Label_7',
      account_id: 'acc',
      provider_label_id: 'Label_7',
      name,
      type: 'user' as const,
    });
    // Saved before its label is known, so the index gets a placeholder name
    upsertThreads([thread('t1', { label_ids: ['Label_7'] }), thread('t2')]);

    upsertLabels([label('Podatki')]);
    expect(found('podatki')).toEqual(['acc_t1']);

    upsertLabels([label('Księgowość')]);
    expect(found('ksiegowosc')).toEqual(['acc_t1']);
    expect(found('podatki')).toEqual([]);
  });

  it('gives the same results after a full rebuild', () => {
    upsertThreads([thread('t1', { subject: 'Łódka' }), thread('t2')]);
    const before = found('lodka');

    rebuildFTSIndex();

    expect(found('lodka')).toEqual(before);
    expect(found('subject')).toEqual(['acc_t2']);
  });
});
