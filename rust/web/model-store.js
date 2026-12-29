// Keeps the files of models in the private storage of this address. It is a
// worker, because only there a file can be written piece by piece. model.js
// starts one for each task and sends { task, file }. The answers are any number
// of { progress }, in bytes, then { result } or { error }, a text for the user.
// "cancel" stops a download.

import { Sha256 } from "./sha256.js";

// The one of wllama, which reads its own files directly and others through the
// page. Beside a file that was checked stands a mark with its hash.
const openFolder = async () =>
  (await navigator.storage.getDirectory()).getDirectoryHandle("cache", { create: true });
const markOf = (name) => `${name}.sha256`;

// Pauses before the next attempt when a download breaks off, in milliseconds.
// An attempt that brought something new starts the list again.
const PAUSES = [500, 1000, 2000, 4000, 8000];
// The longest silence of the server.
const SILENCE = 30_000;
const PROGRESS_EVERY = 100;
// How much is read at once. In between, "cancel" is heard.
const BLOCK = 8 << 20;

class Failure extends Error {
  // Whether the same request may succeed a moment later.
  constructor(text, mayPass = false) {
    super(text);
    this.mayPass = mayPass;
  }
}

const megabytes = (bytes) => Math.ceil(bytes / 2 ** 20);
const noNetwork = () =>
  new Failure("Brak połączenia z serwerem. Sprawdź sieć i spróbuj ponownie.", true);
const badAnswer = (status) => new Failure(
  `Serwer nie wydał pliku modelu (HTTP ${status}). Spróbuj ponownie później.`,
  status === 429 || status >= 500,
);
const noSpace = (needed) =>
  new Failure(`Za mało miejsca. Model potrzebuje ${megabytes(needed)} MB wolnego miejsca.`);
const wrongSize = (actual, expected) => new Failure(
  `Plik modelu jest nieprawidłowy (${megabytes(actual)} MB zamiast ~${megabytes(expected)} MB). `
  + "Spróbuj ponownie.",
);

// The name of the error when the browser or the disk has no space left.
const FULL = "QuotaExceededError";

const stopped = new AbortController();

const tasks = {
  async isInstalled({ name, bytes, sha256 }) {
    try {
      const folder = await openFolder();
      const read = async (it) => (await folder.getFileHandle(it)).getFile();
      const [model, mark] = await Promise.all([read(name), read(markOf(name))]);
      return model.size === bytes && await mark.text() === sha256;
    } catch {
      return false;
    }
  },

  async remove({ name }) {
    const folder = await openFolder();
    // It stays while another tab reads it, and then its mark has to stay too.
    await remove(folder, name);
    await remove(folder, markOf(name));
  },

  // Whether it is there now: not when it was cancelled.
  async download(file) {
    if (await tasks.isInstalled(file)) {
      postMessage({ progress: file.bytes });
      return true;
    }
    const folder = await openFolder();
    const mark = markOf(file.name);
    const part = new Part(await lock(folder, file.name), file.bytes);
    try {
      if (part.length !== file.bytes) {
        // With a mark it was a whole file once, of another version.
        const isOutdated = await remove(folder, mark);
        if (isOutdated || part.length > file.bytes) part.startOver();
      }
      postMessage({ progress: part.length });
      await part.requireSpace();
      await part.hashExisting();
      // The mark does not count here: a tab closed while it writes one leaves it empty.
      if (part.length === file.bytes && part.hash() !== file.sha256) {
        await remove(folder, mark);
        part.startOver();
      }
      if (part.length < file.bytes) await complete(part, file);
    } catch (error) {
      if (stopped.signal.aborted) return false;
      // A full disk harms the whole computer, so the space is given back.
      if (error.name === FULL) part.startOver();
      throw error;
    } finally {
      part.close();
      if (part.length === 0) await remove(folder, file.name);
    }
    await write(folder, mark, file.sha256);
    return true;
  },
};

onmessage = async ({ data }) => {
  if (data === "cancel") {
    stopped.abort();
    return;
  }
  try {
    postMessage({ result: await tasks[data.task](data.file) });
  } catch (error) {
    postMessage({ error: textOf(error, data.file) });
  }
};

function textOf(error, file) {
  if (error instanceof Failure) return error.message;
  if (error.name === FULL) return noSpace(file.bytes).message;
  console.error(error);
  return `Błąd pliku modelu: ${error.message}`;
}

// ------------------------------------------------------------------ the file

// The unfinished file and the hash of what it holds.
class Part {
  #access;
  #whole;
  #hash = new Sha256();
  length;

  constructor(access, whole) {
    this.#access = access;
    this.#whole = whole;
    this.length = access.getSize();
  }

  // Not the last word: Chrome only names a round number, up to 10 GB.
  async requireSpace() {
    const { quota, usage } = (await navigator.storage.estimate?.()) ?? {};
    const missing = this.#whole - this.length;
    if (quota - usage < missing) throw noSpace(missing);
  }

  async hashExisting() {
    const block = new Uint8Array(Math.min(BLOCK, this.length));
    for (let at = 0; at < this.length;) {
      const count = this.#access.read(block, { at });
      this.#hash.update(block.subarray(0, count));
      at += count;
      await wait(0);
    }
  }

  append(bytes) {
    const written = this.#access.write(bytes, { at: this.length });
    // Chrome may write less without an error.
    if (written < bytes.length) throw new DOMException("Not all was written", FULL);
    this.#hash.update(bytes);
    this.length += bytes.length;
  }

  startOver() {
    this.#access.truncate(0);
    this.#hash = new Sha256();
    this.length = 0;
  }

  // Ends the hash: only `startOver` may follow.
  hash() {
    return this.#hash.digest();
  }

  close() {
    this.#access.flush();
    this.#access.close();
  }
}

async function lock(folder, name) {
  const handle = await folder.getFileHandle(name, { create: true });
  try {
    return await handle.createSyncAccessHandle();
  } catch (error) {
    if (error.name !== "NoModificationAllowedError") throw error;
    throw new Failure("Ten model jest już pobierany.");
  }
}

async function write(folder, name, text) {
  const access = await lock(folder, name);
  access.truncate(0);
  access.write(new TextEncoder().encode(text));
  access.flush();
  access.close();
}

// Tells whether it was there.
async function remove(folder, name) {
  try {
    await folder.removeEntry(name);
    return true;
  } catch (error) {
    if (error.name !== "NotFoundError") throw error;
    return false;
  }
}

// --------------------------------------------------------------- the network

// Fetches what is missing of the part and checks the whole.
async function complete(part, file) {
  let pauses = PAUSES.values();
  // The most that was ever there. A server without ranges sends everything
  // again, and one that also breaks off each time must not go on for ever.
  let most = part.length;
  // Without a single byte it ends at once: the user learns that there is no network.
  let isMoving = false;
  while (part.length < file.bytes) {
    try {
      await fetchRest(part, file);
    } catch (error) {
      if (part.length > most) {
        most = part.length;
        pauses = PAUSES.values();
        isMoving = true;
      }
      const { value: pause, done: isEnough } = pauses.next();
      if (stopped.signal.aborted || !error.mayPass || !isMoving || isEnough) throw error;
      await wait(pause);
    }
  }
  if (part.hash() !== file.sha256) {
    part.startOver();
    throw new Failure("Pobrany plik modelu jest uszkodzony. Spróbuj ponownie.");
  }
}

// One request, from the first missing byte on. It always starts at the address
// of the model: the one it leads to is valid for an hour only.
async function fetchRest(part, file) {
  stopped.signal.throwIfAborted();
  const attempt = new AbortController();
  const abort = () => attempt.abort();
  stopped.signal.addEventListener("abort", abort);
  let silence = setTimeout(abort, SILENCE);
  let reported = 0;
  try {
    const response = await reach(fetch(file.url, {
      headers: part.length > 0 ? { Range: `bytes=${part.length}-` } : {},
      // Otherwise the browser may keep a second copy.
      cache: "no-store",
      signal: attempt.signal,
    }));
    if (response.status === 416 && part.length > 0) {
      part.startOver();
      return;
    }
    if (!response.ok) throw badAnswer(response.status);
    begin(part, file, response);
    const reader = response.body.getReader();
    for (;;) {
      const { done, value } = await reach(reader.read());
      if (done) break;
      clearTimeout(silence);
      silence = setTimeout(abort, SILENCE);
      const length = part.length + value.length;
      if (length > file.bytes) throw wrongSize(length, file.bytes);
      part.append(value);
      if (performance.now() - reported >= PROGRESS_EVERY || length === file.bytes) {
        reported = performance.now();
        postMessage({ progress: length });
        // While there is always more data, nothing else is heard, not even "cancel".
        await wait(0);
      }
    }
    if (part.length < file.bytes) throw noNetwork();
  } finally {
    clearTimeout(silence);
    stopped.signal.removeEventListener("abort", abort);
    // Closes the connection if the answer is not wanted any more.
    abort();
  }
}

function begin(part, file, response) {
  const range = /^bytes (\d+)-\d+\/(\d+)$/.exec(response.headers.get("Content-Range"));
  // A server may answer a request for the rest with the whole file.
  const start = response.status === 206 ? Number(range?.[1] ?? part.length) : 0;
  const total = Number(range?.[2] ?? start + Number(response.headers.get("Content-Length")));
  // The only early sign that this is another file.
  if (total > start && total !== file.bytes) throw wrongSize(total, file.bytes);
  if (start === 0) part.startOver();
  if (start !== part.length) throw noNetwork();
}

// Whatever goes wrong on the way to the server is about the network.
const reach = (step) => step.catch((error) => {
  if (!stopped.signal.aborted) console.warn("The download of the model broke off:", error);
  throw noNetwork();
});

function wait(ms) {
  return new Promise((next, stop) => {
    const { signal } = stopped;
    const end = () => stop(signal.reason);
    if (signal.aborted) end();
    signal.addEventListener("abort", end);
    setTimeout(() => {
      signal.removeEventListener("abort", end);
      next();
    }, ms);
  });
}
