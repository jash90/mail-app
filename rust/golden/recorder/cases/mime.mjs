import {
  base64,
  base64Url,
  differs,
  headers,
  htmlPart,
  NOW,
  part,
  textPart,
} from './values.mjs';

const known = headers({
  Subject: 'Test Subject',
  From: 'sender@test.com',
  'Content-Type': 'text/plain',
});

const multipart = (kind, ...parts) => part(`multipart/${kind}`, { parts });

const file = (filename, headerValues, body = {}) =>
  part('image/png', {
    filename,
    headers: headers(headerValues),
    body: { attachmentId: `att-${filename}`, size: 2048, ...body },
  });

const inMail = (...parts) => ({
  messageId: 'm1',
  payload: multipart('mixed', textPart('Hej'), ...parts),
});

const jan = { name: 'Jan', email: 'jan@example.com' };
const ola = { name: null, email: 'ola@example.com' };
const compose = (data) => ({
  data: { to: [ola], subject: 'Test', body: 'Hej', ...data },
});

const HEADER_CASE =
  'Header names of a part are compared letter by letter, so a file of another mail client loses its id or its place';
const VALUE_CASE =
  'Only "inline" in small letters counts, though MIME does not care about case';
const WHOLE_VALUE =
  'The word "inline" is looked for in the whole header, so a file name with it counts';

export default {
  file: 'mime.json',
  source: 'src/features/gmail/helpers/mime.ts',
  functions: {
    getHeader: {
      params: ['headers', 'name'],
      cases: {
        'small letters': { headers: known, name: 'subject' },
        capitals: { headers: known, name: 'SUBJECT' },
        'same letters': { headers: known, name: 'Subject' },
        'name with a hyphen': { headers: known, name: 'content-type' },
        missing: { headers: known, name: 'X-Missing' },
        'no headers': { headers: [], name: 'Subject' },
        'empty value': { headers: headers({ Subject: '' }), name: 'Subject' },
        'the first of two': {
          headers: [
            { name: 'Received', value: 'first' },
            { name: 'received', value: 'second' },
          ],
          name: 'Received',
        },
      },
    },
    extractBody: {
      params: ['payload'],
      cases: {
        'only text': { payload: textPart('Hello World') },
        'only HTML': { payload: htmlPart('<b>HTML</b>') },
        'both forms': {
          payload: multipart(
            'alternative',
            textPart('Plain text'),
            htmlPart('<b>HTML</b>'),
          ),
        },
        'no content': { payload: part('multipart/mixed') },
        'HTML before text': {
          payload: multipart(
            'alternative',
            htmlPart('<i>a</i>'),
            textPart('b'),
          ),
        },
        'nested parts': {
          payload: multipart(
            'mixed',
            multipart(
              'related',
              multipart(
                'alternative',
                textPart('Treść'),
                htmlPart('<p>Treść</p>'),
              ),
              file('logo.png', {}),
            ),
            textPart('Stopka listy'),
          ),
        },
        'the first part of each form wins': {
          payload: multipart(
            'mixed',
            textPart('one'),
            textPart('two'),
            htmlPart('<p>one</p>'),
            htmlPart('<p>two</p>'),
          ),
        },
        'an empty part gives way to the next': {
          payload: multipart('mixed', textPart(''), textPart('second')),
        },
        'a part that decodes to nothing gives way too': {
          payload: multipart(
            'mixed',
            part('text/plain', { data: '=' }),
            textPart('second'),
          ),
        },
        'text of a forwarded message': {
          payload: multipart(
            'mixed',
            part('message/rfc822', {
              filename: 'mail.eml',
              parts: [multipart('alternative', textPart('Przekazana'))],
            }),
          ),
        },
        'other kinds of text': {
          payload: multipart(
            'mixed',
            part('text/calendar', { data: base64Url('BEGIN:VCALENDAR') }),
            part('text/x-amp-html', { data: base64Url('<html amp>') }),
          ),
        },
        'own text next to parts': {
          payload: {
            ...textPart('own'),
            parts: [textPart('part'), htmlPart('<p/>')],
          },
        },
        'part without a body': {
          payload: multipart('mixed', part('text/plain', { body: {} })),
        },
        'ISO-8859-2 bytes': {
          payload: part('text/plain', {
            data: Buffer.from([0xb1, 0xb6, 0xbc]).toString('base64url'),
          }),
        },
        emoji: { payload: textPart('Zdjęcia 📸\r\n') },
      },
    },
    extractAttachments: {
      params: ['messageId', 'payload'],
      cases: {
        none: inMail(),
        'message without parts': { messageId: 'm1', payload: textPart('Hej') },
        'one file': inMail(
          file('faktura.png', {
            'Content-Disposition': 'attachment; filename="faktura.png"',
          }),
        ),
        'picture of the text': inMail(
          file('logo.png', {
            'Content-ID': '<logo@example.com>',
            'Content-Disposition': 'inline; filename="logo.png"',
          }),
        ),
        'nested files keep their order': inMail(
          multipart('related', htmlPart('<p/>'), file('a.png', {})),
          part('message/rfc822', {
            filename: 'mail.eml',
            body: { attachmentId: 'att-mail', size: 10 },
            parts: [multipart('mixed', textPart('x'), file('b.png', {}))],
          }),
          file('zażółć.png', {}),
        ),
        'file without an id': inMail(
          part('text/plain', {
            filename: 'notes.txt',
            data: base64Url('notes'),
          }),
        ),
        'part without a file name': inMail(file('', {})),
        'header names in other letters': differs(
          HEADER_CASE,
          inMail(
            file('logo.png', {
              'Content-Id': '<logo@example.com>',
              'content-disposition': 'inline',
            }),
          ),
        ),
        'inline in capitals': differs(
          VALUE_CASE,
          inMail(file('logo.png', { 'Content-Disposition': 'INLINE' })),
        ),
        'inline in the file name': differs(
          WHOLE_VALUE,
          inMail(
            file('inline-skates.png', {
              'Content-Disposition': 'attachment; filename="inline-skates.png"',
            }),
          ),
        ),
        'message that is only a file': differs(
          'Only the parts below the message are looked at, so a mail that is one file seems to have none',
          { messageId: 'm1', payload: file('skan.png', {}) },
        ),
      },
    },
    createRawEmail: {
      params: ['data'],
      now: NOW,
      cases: {
        'to one person': {
          data: {
            to: [{ name: 'Bob', email: 'bob@test.com' }],
            subject: 'Test',
            body: 'Hello Bob',
          },
        },
        'with copies': {
          data: {
            to: [{ name: null, email: 'to@test.com' }],
            cc: [{ name: 'CC', email: 'cc@test.com' }],
            bcc: [{ name: null, email: 'bcc@test.com' }],
            subject: 'Test',
            body: 'Body',
          },
        },
        reply: {
          data: {
            to: [{ name: null, email: 'to@test.com' }],
            subject: 'Re: Test',
            body: 'Reply body',
            inReplyTo: '<original-msg-id@test.com>',
          },
        },
        'with a sender': compose({ from: jan }),
        'sender without a name': compose({
          from: { name: '', email: 'a@b.pl' },
        }),
        'several people': compose({
          to: [jan, ola],
          cc: [ola, jan],
          bcc: [jan, jan],
        }),
        'nobody in the copies': compose({ cc: [], bcc: [], attachments: [] }),
        'lines of text': compose({ body: 'Cześć,\n\njak się masz?\nJan' }),
        'HTML given': compose({ body: 'plain', bodyHtml: '<p>a &amp; b</p>' }),
        'empty HTML': compose({ body: 'plain', bodyHtml: '' }),
        'empty mail': compose({ subject: '', body: '' }),
        'Polish letters and emoji': compose({
          to: [{ name: 'Łucja', email: 'lucja@example.com' }],
          subject: 'Zdjęcia 📸',
          body: 'Zażółć',
        }),
        'text that looks like HTML': differs(
          'Text is sent as HTML without escaping, so a part of it disappears',
          compose({ body: 'if a<b & c>d\nthen <stop>' }),
        ),
        'quotes in a name': differs(
          'A quotation mark in a name ends the name too early',
          compose({
            to: [{ name: 'Jan "Janek" Kowalski', email: 'jan@example.com' }],
          }),
        ),
        'backslash in a name': differs(
          'A backslash in a name is read as an escape, so it is lost on the way',
          compose({ to: [{ name: 'BIURO\\jan', email: 'jan@example.com' }] }),
        ),
        'line break in the subject': differs(
          'What follows a line break in the subject becomes a header of its own',
          compose({ subject: 'Test\r\nBcc: other@example.com' }),
        ),
        'with a file': differs('The file is announced, but never written', {
          data: {
            to: [ola],
            subject: 'Skan',
            body: 'W załączniku',
            attachments: [
              {
                filename: 'skan.txt',
                mimeType: 'text/plain',
                content: base64('Zażółć'),
              },
            ],
          },
        }),
      },
    },
  },
};
