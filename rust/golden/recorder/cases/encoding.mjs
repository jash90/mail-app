import { base64, base64Url, differs, garbled } from './values.mjs';

const bytes = (...values) => Buffer.from(values).toString('base64');

const encoded = {
  empty: { str: '' },
  'one byte': { str: 'a' },
  'two bytes': { str: 'ab' },
  'three bytes': { str: 'abc' },
  'from the tests': { str: 'Hello' },
  'needs padding': { str: 'Hello World' },
  Polish: { str: 'Zażółć gęślą jaźń' },
  emoji: { str: 'Zdjęcia z Mazur 📸' },
  'both special characters of the alphabet': { str: '>>>???ÿÿÿ' },
  'line breaks and zero': { str: 'a\r\nb\u0000' },
};

const OUT_OF_RANGE =
  'String.fromCodePoint throws, which stops the whole sync; the port shows U+FFFD, as a browser does';
const HALF_PAIR = 'A Rust string cannot hold half of a surrogate pair';

export default {
  file: 'encoding.json',
  source: 'src/features/gmail/helpers/encoding.ts',
  functions: {
    fixTextEncoding: {
      params: ['str'],
      cases: {
        empty: { str: '' },
        'plain ASCII': { str: 'Hello World' },
        'correct Polish': { str: 'Zażółć gęślą jaźń' },
        'one letter garbled': { str: '\u00c5\u0082' },
        'garbled once': { str: garbled('Bartłomiej Żółć') },
        'garbled twice': { str: garbled('Bartłomiej Żółć', 2) },
        'garbled three times': { str: garbled('Bartłomiej Żółć', 3) },
        'garbled four times': { str: garbled('Bartłomiej Żółć', 4) },
        'garbled emoji': { str: garbled('Zdjęcia 📸') },
        'garbled next to a correct letter': { str: `${garbled('ó')} ż` },
        'read as Windows-1252 instead of Latin-1': { str: 'BartÅ‚omiej' },
        'correct Latin-1 letters': { str: 'Café, naïve' },
        'Latin-1 letters that happen to be UTF-8': { str: 'Â©' },
        'no-break space': { str: 'a\u00c2\u00a0b' },
        'byte order mark': { str: garbled('\ufeffŁukasz') },
        'two byte order marks': { str: garbled('\ufeff\ufeffŁukasz') },
        'correct byte order mark': { str: '\ufeffŁukasz' },
        'sequence cut short': { str: garbled('Bartłomiej').slice(0, 5) },
        'overlong sequence': { str: '\u00c0\u0080' },
        'surrogate as UTF-8': { str: '\u00ed\u00a0\u0080' },
        'above the last code point': { str: '\u00f4\u0090\u0080\u0080' },
        'lone continuation byte': { str: '\u0080' },
        'delete character': { str: '\u007f' },
      },
    },
    base64Decode: {
      params: ['data'],
      cases: {
        empty: { data: '' },
        standard: { data: base64('Hello World') },
        'without padding': { data: base64('Hello World').replace(/=+$/, '') },
        'URL-safe': { data: base64Url('Hello+World/Test') },
        'URL-safe alphabet': { data: base64Url('>>>???ÿÿÿ') },
        'standard alphabet': { data: base64('>>>???ÿÿÿ') },
        'both alphabets at once': { data: '-_+/' },
        Polish: { data: base64Url('Zażółć gęślą jaźń') },
        emoji: { data: base64Url('Zdjęcia z Mazur 📸') },
        'lines of 76 characters': {
          data: base64('Zażółć gęślą jaźń. '.repeat(6)).replace(
            /.{76}/g,
            '$&\r\n',
          ),
        },
        'spaces and tabs': { data: ' SGVs\tbG8 ' },
        'characters outside the alphabet': { data: 'SG!Vs.bG8*' },
        'one character left over': { data: 'SGVsbG8sI' },
        'one character': { data: 'S' },
        'only padding': { data: '====' },
        'too much padding': { data: 'SGVsbG8=====' },
        'text after the padding': { data: 'SGk=SGk=' },
        'padding in the middle of a group': { data: 'S=Gk' },
        'bits left over': { data: 'SGl' },
        'byte order mark stays': { data: base64('\ufeffHej') },
        'ISO-8859-2 instead of UTF-8': { data: bytes(0xb1, 0x20, 0xe6, 0x61) },
        'character cut in half': { data: bytes(0x61, 0xe2, 0x98) },
        'two broken sequences': {
          data: bytes(0xf0, 0x9f, 0x61, 0xe2, 0x98, 0x62),
        },
        'surrogates as UTF-8': {
          data: bytes(0xed, 0xa0, 0xbd, 0xed, 0xb8, 0x8a),
        },
        'zero byte': { data: bytes(0x61, 0, 0x62) },
      },
    },
    base64Encode: { params: ['str'], cases: encoded },
    base64UrlEncode: { params: ['str'], cases: encoded },
    decodeHtmlEntities: {
      params: ['text'],
      cases: {
        empty: { text: '' },
        'no entities': { text: 'no entities here' },
        'named entities': { text: '&amp; &lt; &gt; &quot;' },
        apostrophe: { text: 'it&#39;s' },
        hexadecimal: { text: '&#x105;' },
        'hexadecimal in capitals': { text: '&#x1F4F8; &#xF3;&#xf3;' },
        decimal: { text: '&#322;' },
        'leading zeros': { text: '&#0065;&#x0041;' },
        'decoded only once': { text: '&amp;lt; &amp;#39;' },
        'other named entities': { text: 'a&nbsp;b &hellip; &apos;' },
        'names in capitals': { text: '&AMP; &#X41;' },
        'without a semicolon': { text: 'AT&T &amp &#39 R&D;' },
        'nothing between the ends': { text: '&; &#; &#x;' },
        'space inside': { text: '&a b; & amp;' },
        'ampersands in a row': { text: '&&amp;&&#39;&' },
        'Polish letters inside': { text: '&zażółć;' },
        'digits of another script': { text: '&#٣;' },
        zero: { text: 'a&#0;b' },
        'control character of Windows-1252': { text: '&#128;' },
        'last code point': { text: '&#x10FFFF;' },
        'surrogate pair': { text: '&#55357;&#56568; &#xD83D;&#xDCF8;' },
        'half of a surrogate pair': differs(HALF_PAIR, { text: 'a&#55357;b' }),
        'surrogate pair the wrong way round': differs(HALF_PAIR, {
          text: '&#56568;&#55357;',
        }),
        'surrogate pair torn apart': differs(HALF_PAIR, {
          text: '&#55357; &#56568;',
        }),
        'above the last code point': differs(OUT_OF_RANGE, {
          text: 'a &#x110000; b',
        }),
        'number too big for any integer': differs(OUT_OF_RANGE, {
          text: 'a &#99999999999999999999999; &#xFFFFFFFFFFFFFFFFFFFF; b',
        }),
      },
    },
  },
};
