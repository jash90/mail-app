import { differs, garbled, headers } from './values.mjs';

const known = headers({ Subject: 'Hello World', From: 'test@example.com' });

export default {
  file: 'text.json',
  source: 'src/features/gmail/helpers/text.ts',
  functions: {
    cleanHeaderText: {
      params: ['headers', 'name', 'fallback'],
      cases: {
        found: { headers: known, name: 'Subject' },
        'missing with a fallback': {
          headers: known,
          name: 'X-Custom',
          fallback: 'default',
        },
        'missing without a fallback': { headers: known, name: 'X-Missing' },
        'empty header': {
          headers: headers({ Subject: '' }),
          name: 'Subject',
          fallback: '(No Subject)',
        },
        'header of spaces': {
          headers: headers({ Subject: ' ' }),
          name: 'Subject',
          fallback: '(No Subject)',
        },
        garbled: {
          headers: headers({ subject: garbled('Zażółć gęślą jaźń', 2) }),
          name: 'Subject',
        },
        'garbled fallback': {
          headers: [],
          name: 'Subject',
          fallback: garbled('ł'),
        },
        'entities stay': {
          headers: headers({ Subject: 'Dom &amp; Ogród' }),
          name: 'Subject',
        },
      },
    },
    cleanSnippet: {
      params: ['snippet'],
      cases: {
        ampersand: { snippet: 'Hello &amp; World' },
        apostrophe: { snippet: 'It&#39;s great' },
        plain: { snippet: 'No entities' },
        empty: { snippet: '' },
        'garbled text stays': { snippet: `${garbled('ł')} &lt;b&gt;` },
        'emoji as a surrogate pair': { snippet: 'Zdjęcia &#55357;&#56568;' },
        'above the last code point': differs(
          'String.fromCodePoint throws, which stops the whole sync; the port shows U+FFFD, as a browser does',
          { snippet: 'a &#x110000; b' },
        ),
      },
    },
  },
};
