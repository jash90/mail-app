import { differs } from './values.mjs';

const boundary = 'batch_boundary';
const respond = (...lines) => ({ responseText: lines.join('\r\n'), boundary });
const START = `--${boundary}`;
const END = `--${boundary}--`;
const TYPE = 'Content-Type: application/http';

const answer = (id, status, ...body) => [
  START,
  TYPE,
  `Content-ID: <response-${id}>`,
  '',
  `HTTP/1.1 ${status}`,
  'Content-Type: application/json; charset=UTF-8',
  '',
  ...body,
];

/** A message with parts within parts. Each level is an object and a list. */
const nested = (levels) =>
  levels === 0 ? '{}' : `{"parts": [${nested(levels - 1)}]}`;

const getDepth = (value) =>
  value !== null && typeof value === 'object'
    ? 1 + Math.max(0, ...Object.values(value).map(getDepth))
    : 0;

/** The recording itself is JSON that the port has to read. */
const MAX_DEPTH = 100;

export default {
  file: 'batch.json',
  source: 'src/features/gmail/helpers/batch.ts',
  functions: {
    parseMultipartResponseWithStatus: {
      call: (parse, { responseText, boundary }) =>
        parse(responseText, boundary).map((part) => {
          const depth = getDepth(part.body);
          return depth > MAX_DEPTH ? { ...part, body: { depth } } : part;
        }),
      cases: {
        'one part': respond(
          ...answer('item1', '200 OK', '{"id": "msg1", "threadId": "t1"}'),
          END,
        ),
        'two parts': respond(
          ...answer('a', '200 OK', '{"id": "a"}'),
          ...answer(
            'b',
            '404 Not Found',
            '{"error": {"code": 404, "message": "Not Found"}}',
          ),
          END,
        ),
        'no body': respond(...answer('x', '204 No Content', ''), END),
        'broken JSON': respond(
          ...answer('z', '200 OK', '{not valid json'),
          END,
        ),
        'broken JSON with both braces': respond(
          ...answer('z', '200 OK', '{"id": "a",}'),
          END,
        ),
        empty: { responseText: '', boundary },
        'without an id': respond(
          START,
          TYPE,
          '',
          'HTTP/1.1 200 OK',
          '',
          '{"id": "no-content-id"}',
          END,
        ),
        'without a status': respond(START, TYPE, '', '{"id": "a"}', END),
        'line feeds only': {
          responseText: answer('a', '200 OK', '{"id": "a"}', END).join('\n'),
          boundary,
        },
        'JSON over several lines': respond(
          ...answer('a', '200 OK', '{', '  "a": {"b": [1, {"c": null}]}', '}'),
          END,
          '',
        ),
        'text around the JSON': respond(
          ...answer('a', '200 OK', 'before {"id": "a"} after'),
          END,
        ),
        'list instead of an object': respond(
          ...answer('a', '200 OK', '[{"id": "a"}, {"id": "b"}]'),
          END,
        ),
        'header in other letters': respond(
          START,
          'content-id: <response-a>',
          '',
          'HTTP/1.1 429 Too Many Requests',
          '',
          '{}',
          END,
        ),
        'spaces around the id': respond(
          START,
          'Content-ID:   < response-item 1 >',
          '',
          'HTTP/1.1 200 OK',
          END,
        ),
        'id on the next line': respond(
          START,
          'Content-ID:',
          ' <response-19a3d0de+1>',
          '',
          'HTTP/1.1 200 OK',
          END,
        ),
        'more brackets after the id': respond(
          START,
          'Content-ID: <response-a> <b>',
          '',
          'HTTP/1.1 200 OK',
          END,
        ),
        'id without the word response': respond(
          START,
          'Content-ID: <item1>',
          '',
          'HTTP/1.1 200 OK',
          END,
        ),
        'id over two lines': respond(
          START,
          'Content-ID: <response-a',
          ' b>',
          '',
          'HTTP/1.1 200 OK',
          END,
        ),
        'HTTP/2': respond(START, TYPE, '', 'HTTP/2 200', '', '{}', END),
        'boundary with signs of a regular expression': {
          responseText:
            '--b.+(1)\r\n\r\nHTTP/1.1 200 OK\r\n\r\n{}\r\n--b.+(1)--',
          boundary: 'b.+(1)',
        },
        'the last closing line is missing': respond(
          ...answer('a', '200 OK', '{"id": "a"}'),
        ),
        'escapes and emoji': respond(
          ...answer(
            'a',
            '200 OK',
            '{"snippet": "Zdj\\u0119cia \\ud83d\\udcf8 📸 \\u003cb\\u003e"}',
          ),
          END,
        ),
        'half of an emoji': differs(
          'JavaScript keeps half of a surrogate pair, which a text in Rust cannot hold; the port shows U+FFFD, as a browser does',
          respond(
            ...answer(
              'a',
              '200 OK',
              '{"snippet": "Zdj\\u0119cia \\ud83d", "id": "\\udcf8\\ud83d\\udcf8"}',
            ),
            END,
          ),
        ),
        'backslash before the letters of an escape': respond(
          ...answer('a', '200 OK', '{"snippet": "C:\\\\ud83d"}'),
          END,
        ),
        'as many parts within parts as the port reads': respond(
          ...answer('a', '200 OK', nested(63)),
          END,
        ),
        'more parts within parts': differs(
          'The port reads 128 levels of JSON, because its stack is not without end; the thread counts as unreadable',
          respond(...answer('a', '200 OK', nested(64)), END),
        ),
        'numbers of every kind': respond(
          ...answer(
            'a',
            '200 OK',
            '{"a": 0, "b": -12, "c": 1.5, "d": 9007199254740991}',
          ),
          END,
        ),
      },
    },
  },
};
