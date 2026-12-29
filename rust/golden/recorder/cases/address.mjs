import { differs, garbled, headers } from './values.mjs';

const NAME_BOUNDARY =
  'The expression loses the address when there is not exactly one space before the bracket';
const QUOTES_IN_NAME =
  'The expression loses the address when the name has a quotation mark inside';

const from = (...values) =>
  values.map((value) => ({
    payload: { headers: value === null ? [] : headers({ From: value }) },
  }));

export default {
  file: 'address.json',
  source: 'src/features/gmail/helpers/address.ts',
  functions: {
    parseEmailAddress: {
      params: ['addressString'],
      cases: {
        'name and address': { addressString: 'John Doe <john@example.com>' },
        'quoted name': { addressString: '"Jane Smith" <jane@example.com>' },
        'bare address': { addressString: 'user@example.com' },
        'address in brackets': { addressString: '<user@example.com>' },
        'space instead of a name': { addressString: ' <user@example.com>' },
        empty: { addressString: '' },
        'comma in a quoted name': {
          addressString: '"Kowalski, Jan" <jan@example.com>',
        },
        'empty quotes': { addressString: '"" <jan@example.com>' },
        'space in quotes': { addressString: '" " <jan@example.com>' },
        'single quotes': { addressString: "'Jan' <jan@example.com>" },
        'quotation mark never closed': {
          addressString: '"Jan Kowalski <jan@example.com>',
        },
        'quotation mark never opened': {
          addressString: 'Jan Kowalski" <jan@example.com>',
        },
        'address as the name': {
          addressString: '"jan@example.com" <jan@example.com>',
        },
        'spaces around the name': {
          addressString: '  Jan Kowalski  <jan@example.com>',
        },
        'spaces inside the quotes': {
          addressString: '" Jan  Kowalski " <jan@example.com>',
        },
        'tab before the address': { addressString: 'Jan\t<jan@example.com>' },
        'no-break space before the address': {
          addressString: 'Jan\u00a0<jan@example.com>',
        },
        'byte order mark before the address': {
          addressString: 'Jan\ufeff<jan@example.com>',
        },
        'line break in the name': {
          addressString: '"Jan\r\n Kowalski" <jan@example.com>',
        },
        'bracket in the name': {
          addressString: 'Dom > Ogród <ogrod@example.com>',
        },
        'other bracket in the name': {
          addressString: 'Dom < Ogród <ogrod@example.com>',
        },
        'garbled name': {
          addressString: `${garbled('Łukasz')} <l@example.com>`,
        },
        'garbled quoted name': {
          addressString: `"${garbled('Łukasz Żółć', 2)}" <l@example.com>`,
        },
        'emoji in the name': { addressString: 'Ola 🌿 <ola@example.com>' },
        'name without brackets': {
          addressString: 'Jan Kowalski jan@example.com',
        },
        'two spaces and no brackets': {
          addressString: 'Jan Kowalski  jan@example.com',
        },
        'quoted name without brackets': {
          addressString: '"Jan Kowalski" jan@example.com',
        },
        'bracket never closed': { addressString: 'Jan <jan@example.com' },
        'bracket never opened': { addressString: 'jan@example.com>' },
        'only a name': { addressString: 'Jan' },
        'no recipients': { addressString: 'undisclosed-recipients:;' },
        'space inside the brackets': {
          addressString: 'Jan <jan@example.com >',
        },
        'next line character is no space': {
          addressString: 'Jan\u0085jan@example.com',
        },
        'backslash in the name': {
          addressString: '"BIURO\\jan" <jan@example.com>',
        },
        'no space before the bracket': differs(NAME_BOUNDARY, {
          addressString: 'Jan<jan@example.com>',
        }),
        'no space after the quotes': differs(NAME_BOUNDARY, {
          addressString: '"Jan Kowalski"<jan@example.com>',
        }),
        'two spaces after the quotes': differs(NAME_BOUNDARY, {
          addressString: '"Jan Kowalski"  <jan@example.com>',
        }),
        'next line character before the address': differs(NAME_BOUNDARY, {
          addressString: 'Jan\u0085<jan@example.com>',
        }),
        'escaped quotes in the name': differs(QUOTES_IN_NAME, {
          addressString: '"\\"Dom i Ogród\\" Sp. z o.o." <biuro@example.com>',
        }),
        'nickname in escaped quotes': differs(QUOTES_IN_NAME, {
          addressString: '"Jan \\"Janek\\" Kowalski" <jan@example.com>',
        }),
        'nickname in quotes': differs(QUOTES_IN_NAME, {
          addressString: 'Jan "Janek" Kowalski <jan@example.com>',
        }),
        'half of the name in quotes': differs(QUOTES_IN_NAME, {
          addressString: '"Jan" Kowalski <jan@example.com>',
        }),
        'both ends of the name in quotes': differs(QUOTES_IN_NAME, {
          addressString: '"Dom" i "Ogród" <biuro@example.com>',
        }),
        'escaped backslash in the name': differs(
          'A backslash in a quoted name is written twice, and the name shows both',
          { addressString: '"BIURO\\\\jan" <jan@example.com>' },
        ),
        'space after the address': differs(
          'The whole text becomes the address when a space follows it',
          { addressString: 'Jan Kowalski <jan@example.com> ' },
        ),
        'empty brackets': differs('The bracket becomes the address', {
          addressString: '<>',
        }),
        'name as a comment': differs(
          'The last word of the comment becomes the address; cron and older mailing lists write it this way',
          { addressString: 'root@example.com (Cron Daemon)' },
        ),
      },
    },
    parseEmailAddressList: {
      params: ['addressString'],
      cases: {
        empty: { addressString: '' },
        'two addresses': {
          addressString: 'Alice <alice@test.com>, bob@test.com',
        },
        'one address': { addressString: 'single@test.com' },
        'spaces around the comma': {
          addressString: 'a@example.com ,\r\n\tb@example.com',
        },
        'invisible characters around the addresses': {
          addressString: '\ufeffa@example.com\u00a0,\u3000b@example.com\ufeff',
        },
        'next line character is no space': {
          addressString: 'a@example.com\u0085, b@example.com',
        },
        'comma in a name without quotes': {
          addressString: 'Kowalski, Jan <jan@example.com>',
        },
        'quotation mark never closed': {
          addressString: '"Jan <jan@example.com>, Ola <ola@example.com>',
        },
        'comma in a quoted name': differs(
          'The list is split at the comma inside the quotes',
          {
            addressString:
              '"Kowalski, Jan" <jan@example.com>, "Nowak, Anna" <anna@example.com>',
          },
        ),
        'comma after an escaped quotation mark': differs(
          'The list is split at the comma inside the quotes',
          {
            addressString:
              '"\\"Dom\\", Ogród" <biuro@example.com>, ola@example.com',
          },
        ),
        'comma at the end': differs(
          'Nothing after the last comma becomes a person without an address',
          { addressString: 'a@example.com, ' },
        ),
        'only a space': differs(
          'A header without an address becomes a person without an address',
          { addressString: ' ' },
        ),
      },
    },
    extractParticipants: {
      params: ['messages'],
      cases: {
        'no messages': { messages: [] },
        'two people': {
          messages: from('Jan <jan@example.com>', '"Ola" <ola@example.com>'),
        },
        'the last name of an address wins, in the first place': {
          messages: from(
            'jan@example.com',
            'Ola <ola@example.com>',
            'Jan Kowalski <jan@example.com>',
          ),
        },
        'letter case makes another address': {
          messages: from('Jan <Jan@example.com>', 'Jan <jan@example.com>'),
        },
        'without a sender': { messages: from(null, '', 'ola@example.com') },
        'header names in small letters': {
          messages: [
            { payload: { headers: headers({ from: 'jan@example.com' }) } },
          ],
        },
        'two sender headers': {
          messages: [
            {
              payload: {
                headers: [
                  { name: 'From', value: 'first@example.com' },
                  { name: 'From', value: 'second@example.com' },
                ],
              },
            },
          ],
        },
        'garbled name': {
          messages: from(`${garbled('Łucja')} <l@example.com>`),
        },
      },
    },
  },
};
