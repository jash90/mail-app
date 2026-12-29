import { differs, garbled, message, NOW } from './values.mjs';

const thread = (messages, rest = {}) => ({
  accountId: 'acc',
  thread: { id: 't1', historyId: '7', ...rest, messages },
});
const jan = { From: 'Jan <jan@example.com>', Subject: 'Hej' };
const sent = (values, rest) => message({ ...jan, ...values }, rest);
const autoReply = (value) => thread([sent({ 'Auto-Submitted': value })]);

export default {
  file: 'transform.json',
  source: 'src/features/gmail/threads/transform.ts',
  functions: {
    mapGmailThreadToEmailThread: {
      params: ['accountId', 'thread'],
      now: NOW,
      cases: {
        'one unread message': thread([
          sent({}, { labelIds: ['INBOX', 'UNREAD'], snippet: 'Cześć' }),
        ]),
        'a conversation': thread([
          sent({}, { labelIds: ['INBOX', 'IMPORTANT'], snippet: 'one' }),
          message(
            { From: '"Ola" <ola@example.com>', Subject: 'Re: Hej' },
            {
              id: 'm2',
              labelIds: ['SENT', 'IMPORTANT', 'STARRED'],
              snippet: 'two',
              internalDate: '1798441200123',
            },
          ),
          sent(
            {},
            { id: 'm3', labelIds: ['UNREAD', 'INBOX'], snippet: 'three' },
          ),
        ]),
        'no messages': thread([]),
        'messages missing': {
          accountId: 'acc',
          thread: { id: 't1', historyId: '7' },
        },
        'labels missing': thread([sent({}, { labelIds: undefined })]),
        archived: thread([sent({}, { labelIds: ['Label_work'] })]),
        'in the trash': thread([sent({}, { labelIds: ['TRASH'] })]),
        'without a subject': thread([message({ From: 'jan@example.com' })]),
        'empty subject': thread([sent({ Subject: '' })]),
        'garbled subject': thread([sent({ Subject: garbled('Zażółć', 2) })]),
        'without a sender': thread([message({ Subject: 'Hej' })]),
        'newsletter by its id': thread([
          sent({ 'List-Id': '<list.example.com>' }),
        ]),
        'newsletter by the way out': thread([
          sent({}),
          sent({ 'list-unsubscribe': '<mailto:out@example.com>' }),
        ]),
        'empty newsletter headers': thread([
          sent({ 'List-Id': '', 'List-Unsubscribe': '' }),
        ]),
        'automatic reply': autoReply('auto-replied'),
        'sent by a person': autoReply('No'),
        'empty header of automatic replies': autoReply(''),
        'snippet of the thread': thread([sent({}, { snippet: 'message' })], {
          snippet: 'Dom &amp; Ogr&#243;d',
        }),
        'empty snippet of the thread': thread(
          [sent({}, { snippet: 'It&#39;s' })],
          { snippet: '' },
        ),
        'before 1970': thread([sent({}, { internalDate: '-1000' })]),
        'without a date': differs(
          'An invalid date throws, which stops the whole sync; the port leaves the thread out',
          thread([sent({}, { internalDate: '' })]),
        ),
        'entity above the last code point': differs(
          'String.fromCodePoint throws, which stops the whole sync; the port shows U+FFFD, as a browser does',
          thread([sent({}, { snippet: '&#x110000;' })]),
        ),
        'message without headers': thread([message({})]),
        'header without a value': thread([sent({ Subject: undefined })]),
      },
    },
  },
};
