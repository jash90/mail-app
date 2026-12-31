// Run with Node 24+. No external traffic.
import assert from 'node:assert/strict';
import test from 'node:test';

for (const path of ['../src/shared/services/kateTelemetry.ts']) {
  test(path, async (t) => {
    const { mirrorError, mirrorEvent } = await import(path);
    const sent = [];
    t.mock.method(globalThis, 'fetch', async (url, options) => {
      sent.push({ url, body: JSON.parse(options.body) });
      throw new Error('offline');
    });
    const error = Object.freeze({
      user: { email: 'private' },
      exception: { values: [{ type: 'TypeError', value: 'private', stacktrace: {
        frames: [{ filename: '/private/main.jsbundle?private', function: 'load', lineno: 1, colno: 4213, vars: { private: true } }],
      } }] },
    });
    assert.equal(mirrorError(null), null);
    assert.equal(sent.length, 0);
    assert.equal(mirrorError(error), error);
    assert.equal(sent.length, 1);
    assert.match(sent[0].url, /\/error$/);
    assert.equal(sent[0].body.frames[0].filename, 'main.jsbundle');
    assert.equal(sent[0].body.frames[0].lineno, 1);
    assert.match(sent[0].body.message, /main\.jsbundle at line 1:4213/);
    if (mirrorEvent) {
      for (const event of ['$snapshot', '$identify', '$set', '$exception']) mirrorEvent({ event });
      assert.equal(sent.length, 1);
      const capture = { event: 'opened', properties: { count: 2, email: 'private', $session_id: 'private' } };
      assert.equal(mirrorEvent(capture), capture);
      assert.equal(sent.length, 2);
      assert.match(sent[1].url, /\/event$/);
      assert.deepEqual(sent[1].body.properties, { count: 2 });
    }
    assert.ok(!JSON.stringify(sent).includes('private'));
  });
}
