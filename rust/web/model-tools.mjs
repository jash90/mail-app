// What model-smoke.mjs and download-smoke.mjs need: a server for the file of a
// model, and what they ask of web/model.js in the page of the app.

import { once } from "node:events";
import fs from "node:fs";
import http from "node:http";
import { Readable } from "node:stream";
import { setTimeout as pause } from "node:timers/promises";

// Serves it the way Hugging Face does: from another origin, over a redirect to
// yet another one, with CORS and ranges, and free to be cached. On demand it
// misbehaves, one entry of `faults` for each request:
//   { status }          answers with an error
//   { bytes, isCut }    stops after so many bytes: cuts the line or falls silent
//   { hasNoRanges }     sends the whole file whatever it was asked for
//   { extraBytes }      claims that the file is longer
//   { pace }            sends only so many bytes every 20 ms
// `content` is a buffer or the path of a file.
export async function serveModel(content) {
  const isPath = typeof content === "string";
  const size = isPath ? fs.statSync(content).size : content.length;
  const read = (start) => isPath
    ? fs.createReadStream(content, { start, highWaterMark: 1 << 20 })
    : Readable.from(pieces(content.subarray(start), 1 << 20));
  // The `Range` of each request, or undefined.
  const asked = [];
  const faults = [];

  const server = http.createServer(async (request, answer) => {
    const elsewhere = `http://localhost:${server.address().port}/stored`;
    answer.setHeader("Access-Control-Allow-Origin", "*");
    answer.setHeader("Access-Control-Expose-Headers", "*");
    // The browser may keep a copy, and then it would not ask again.
    answer.setHeader("Cache-Control", "max-age=3600");
    if (request.url !== "/stored") {
      answer.writeHead(302, { Location: elsewhere }).end();
      return;
    }
    asked.push(request.headers.range);
    const fault = faults.shift() ?? {};
    if (fault.status) {
      answer.writeHead(fault.status).end();
      return;
    }
    const total = size + (fault.extraBytes ?? 0);
    const range = /^bytes=(\d+)-$/.exec(request.headers.range ?? "");
    const start = range && !fault.hasNoRanges ? Number(range[1]) : 0;
    if (start > 0) {
      answer.writeHead(206, {
        "Content-Length": total - start,
        "Content-Range": `bytes ${start}-${total - 1}/${total}`,
      });
    } else {
      answer.writeHead(200, { "Content-Length": total });
    }
    await send(answer, read(start), fault);
  });
  server.listen(0, "127.0.0.1");
  await once(server, "listening");

  return {
    url: `http://127.0.0.1:${server.address().port}/model.gguf`,
    size,
    asked,
    faults,
    // What was asked since the last call.
    takeAsked: () => asked.splice(0),
    close: () => {
      server.close();
      server.closeAllConnections();
    },
  };
}

async function send(answer, content, { bytes = Infinity, isCut, pace }) {
  let left = bytes;
  for await (const whole of content) {
    for (const piece of pieces(whole, pace ?? whole.length)) {
      const part = piece.subarray(0, left);
      await new Promise((sent) => answer.write(part, sent));
      if (answer.destroyed) return;
      left -= part.length;
      if (left === 0) {
        // What was written has to get out before the line is cut.
        await pause(100);
        if (isCut) answer.destroy();
        return;
      }
      if (pace) await pause(20);
    }
  }
  answer.end();
}

function* pieces(buffer, length) {
  for (let at = 0; at < buffer.length; at += length) yield buffer.subarray(at, at + length);
}

// --------------------------------------------------------------- the bridge

export const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// The same module that the app uses, as one page has only one of each.
export const bridgeOf = (page) => page.evaluateHandle(() =>
  import(new URL("model.js", document.querySelector("script[type=module]").src)));

export const isInstalled = (bridge, file) => bridge.evaluate((it, file) => it.isInstalled(file), file);

// Cancels as soon as `cancelAt` bytes are there.
export const download = (bridge, file, cancelAt) => bridge.evaluate(async (it, { file, cancelAt }) => {
  const start = performance.now();
  const progress = [];
  let cancelled;
  const work = it.download(file, (done) => {
    progress.push(done);
    if (cancelled || !(done >= cancelAt)) return;
    cancelled = performance.now();
    it.cancelDownload();
  }).then((isThere) => ({ isThere }), ({ message }) => ({ error: message }));
  // Not even for a line with 100 KB a second.
  const patience = 300_000 + file.bytes / 100;
  const tooLong = new Promise((end) => setTimeout(end, patience, { error: "still not over" }));
  const answer = await Promise.race([work, tooLong]);
  const end = performance.now();
  return { ...answer, progress, ms: end - start, msToStop: end - cancelled };
}, { file, cancelAt });

export const remove = (bridge, file) => bridge.evaluate((it, file) => it.remove(file), file);

// The name and the size of all models and marks that the browser keeps.
export const stored = (page) => page.evaluate(async () => {
  const root = await navigator.storage.getDirectory();
  const files = {};
  for await (const folder of root.values()) {
    for await (const file of folder.values()) files[file.name] = (await file.getFile()).size;
  }
  return files;
});
