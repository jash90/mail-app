import {
  differs,
  garbled,
  htmlPart,
  message,
  part,
  textPart,
} from './values.mjs';

const parse = (values, rest) => ({
  accountId: 'acc',
  message: message(values, rest),
});
const jan = { From: 'Jan <jan@example.com>' };

export default {
  file: 'messages.json',
  source: 'src/features/gmail/services/messages.ts',
  leftOut: ['getMessage', 'getThreadMessages', 'getSavedThreadMessages'],
  functions: {
    parseGmailMessage: {
      params: ['accountId', 'message'],
      cases: {
        'every header': parse(
          {
            From: '"Jan Kowalski" <jan@example.com>',
            To: 'Ola <ola@example.com>, bot@example.com',
            Cc: 'cc@example.com',
            Bcc: 'bcc@example.com',
            'Reply-To': 'Biuro <biuro@example.com>',
            Subject: 'Hej',
            'Message-ID': '<3@example.com>',
            'In-Reply-To': '<2@example.com>',
            References: '<1@example.com>\r\n\t<2@example.com>',
            'List-Id': '<list.example.com>',
            'Auto-Submitted': 'auto-generated',
          },
          { snippet: 'Dom &amp; Ogród', sizeEstimate: 4321 },
        ),
        'no headers': parse({}),
        'empty headers': parse({
          From: '',
          To: '',
          Cc: '',
          'Reply-To': '',
          Subject: '',
          'Message-Id': '',
          'In-Reply-To': '',
        }),
        'garbled subject and name': parse({
          From: `${garbled('Żaneta')} <z@example.com>`,
          Subject: garbled('Zdjęcia 📸'),
        }),
        'both forms and a file': parse(jan, {
          id: 'm9',
          payload: part('multipart/mixed', {
            parts: [
              part('multipart/alternative', {
                parts: [textPart('Treść'), htmlPart('<p>Treść</p>')],
              }),
              part('application/pdf', {
                filename: 'umowa.pdf',
                body: { attachmentId: 'att-1', size: 77 },
              }),
            ],
          }),
        }),
        'text only': parse(jan, { payload: textPart('Treść\n') }),
        'newsletter by the way out': parse({
          ...jan,
          'List-Unsubscribe': '<x>',
        }),
        'sent by a person': parse({ ...jan, 'Auto-Submitted': 'NO' }),
        'without a date': parse(jan, { internalDate: 'soon' }),
        'other characters between the references': parse({
          ...jan,
          References: '<1@a>\u00a0<2@a>\ufeff<3@a>\u0085<4@a>',
        }),
        'empty references': differs(
          'An empty header becomes one empty reference',
          parse({ ...jan, References: '' }),
        ),
        'spaces around the references': differs(
          'Spaces at the ends become empty references',
          parse({ ...jan, References: ' <1@example.com>  <2@example.com> ' }),
        ),
        'entity above the last code point': differs(
          'String.fromCodePoint throws and the message is dropped; the port shows U+FFFD, as a browser does',
          parse(jan, { snippet: 'a &#x110000; b' }),
        ),
      },
    },
  },
};
