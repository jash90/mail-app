// The language model of the app: wllama, which is llama.cpp for browsers. The
// other side is crates/mail-app/src/worker/browser.rs, which asks for one thing
// after the other. `file` has the name, url, bytes and sha256 of a model in
// mail_app_core::models. An error holds a text for the user.

const WLLAMA = new URL("./wllama/", import.meta.url).href;
// The folder of a build has the name that sw.js gives to its cache.
const CACHE = `mail ${new URL(".", import.meta.url).pathname.split("/").at(-2)}`;

const UNSUPPORTED = "Ta przeglądarka nie obsługuje modelu. Otwórz aplikację w aktualnej wersji "
  + "Chrome, Edge, Firefox lub Safari, w zwykłym oknie, a nie w prywatnym.";
// wllama needs SIMD and exceptions. This is a WebAssembly module with both.
const NEEDED = Uint8Array.of(
  0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 96, 0, 0, 3, 2, 1, 0,
  10, 13, 1, 11, 0, 6, 64, 65, 0, 253, 15, 26, 25, 11, 11,
);

// ------------------------------------------------------------------ the file

export async function isInstalled(file) {
  try {
    const isThere = await ask("isInstalled", file);
    // A new build has a new cache.
    if (isThere) keepWllama();
    return isThere;
  } catch {
    return false;
  }
}

let downloading;

// Goes on with what an earlier attempt has left. `onProgress` gets the bytes
// that are there. False when it was cancelled.
export async function download(file, onProgress) {
  downloading = new AbortController();
  const { signal } = downloading;
  if (!(await isSupported())) throw new Error(UNSUPPORTED);
  // Otherwise the browser may delete the model when the disk gets full. Firefox
  // asks the user, and nobody has to wait for the answer.
  navigator.storage.persist?.().catch(() => {});
  const isThere = await ask("download", file, { signal, onProgress });
  // From now on a cancel only ends the waiting: the model is there.
  if (isThere) await Promise.race([keepWllama(), cancelled(signal)]);
  return isThere;
}

const cancelled = (signal) => new Promise((end) => {
  if (signal.aborted) end();
  signal.addEventListener("abort", end);
});

export function cancelDownload() {
  downloading?.abort();
}

export async function remove(file) {
  await release();
  await ask("remove", file);
}

// One task for model-store.js.
function ask(task, file, { signal, onProgress } = {}) {
  const store = new Worker(new URL("./model-store.js", import.meta.url), { type: "module" });
  return new Promise((resolve, reject) => {
    store.onmessage = ({ data }) => {
      if ("progress" in data) onProgress(data.progress);
      else if ("error" in data) reject(new Error(data.error));
      else resolve(data.result);
    };
    store.onerror = () => reject(new Error(UNSUPPORTED));
    store.postMessage({ task, file });
    const cancel = () => store.postMessage("cancel");
    if (signal?.aborted) cancel();
    signal?.addEventListener("abort", cancel);
  }).finally(() => store.terminate());
}

async function isSupported() {
  try {
    // Firefox and Safari refuse it in private windows.
    await navigator.storage.getDirectory();
  } catch {
    return false;
  }
  return WebAssembly.validate(NEEDED);
}

// For a start without a network. Nobody needs these 10 MB before there is a
// model, so they are not in the list of sw.js, which serves all that the cache has.
async function keepWllama() {
  try {
    const cache = await caches.open(CACHE);
    const script = `${WLLAMA}index.js`;
    // Comes last, so the rest is there too.
    if (await cache.match(script)) return;
    const { wasmPath } = (await newEngine()).getWorkerResources();
    for (const url of [wasmPath, script]) await cache.add(url);
  } catch (error) {
    // The next start of the app tries again.
    console.warn("The model will not work without a network:", error);
  }
}

// ---------------------------------------------------------------- the engine

// The model in memory, and its state before the first prompt.
let engine;
let blank;
let writing;
// Whether the GPU does the work. Once it has failed, it does not any more until
// the page is loaded again.
let usesGpu;
let isGpuProven = false;
// Since a model went there, until the app releases it.
let isGpuBusy = false;

// The key in localStorage for the build whose model was too much for the GPU.
const TOO_MUCH = "model without GPU";

// app.js calls it when the browser has taken the graphics away and the page has
// to start again. If the model was using them, it does without them until there
// is a new build: after a second time Chrome gives the page no graphics at all,
// and then not even the list of mails shows.
export function graphicsLost() {
  if (isGpuBusy) localStorage.setItem(TOO_MUCH, CACHE);
}

async function newEngine() {
  const { Wllama } = await import(`${WLLAMA}index.js`);
  const quiet = () => {};
  const logger = { debug: quiet, log: quiet, warn: quiet, error: console.error };
  const next = new Wllama({ default: `${WLLAMA}wllama.wasm` }, { logger });
  // For browsers without JSPI or relaxed SIMD. By itself wllama would take it
  // from a public server.
  next.setCompat({ wasm: `${WLLAMA}wllama-compat.wasm` });
  return next;
}

// Without 16-bit numbers llama.cpp leaves the GPU alone.
async function hasGpu() {
  if (localStorage.getItem(TOO_MUCH) === CACHE) return false;
  const adapter = await navigator.gpu?.requestAdapter().catch(() => null);
  return adapter?.features.has("shader-f16") ?? false;
}

// Some browsers compute nonsense on the GPU and report no error: WebKit 27 does.
// Every model can count.
async function canCount(next) {
  const { choices: [{ text }] } = await next.createCompletion({
    prompt: "1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24,",
    max_tokens: 8,
    temperature: 0,
  });
  return text.includes("25, 26");
}

export async function load(file) {
  if (engine) return;
  usesGpu ??= await hasGpu();
  try {
    await start(file, usesGpu);
  } catch (error) {
    if (!usesGpu) throw error;
    await start(file, false);
    // Only now it is clear that neither the file nor the network was to blame.
    usesGpu = false;
  }
}

async function start(file, isOnGpu) {
  let next;
  try {
    // Its mark counts too: another tab may be writing the file again.
    const isThere = await isInstalled(file);
    next = await newEngine();
    const model = isThere && await next.cacheManager.open(file.name);
    if (!model) throw new Error(`brak pliku ${file.name}`);
    if (isOnGpu) isGpuBusy = true;
    // The same numbers as in mail-llm.
    await next.loadModel([model], {
      n_ctx: 2048,
      n_batch: 128,
      n_ubatch: 128,
      n_parallel: 1,
      n_ctx_checkpoints: 0,
      n_threads: Math.min(4, navigator.hardwareConcurrency),
      n_gpu_layers: isOnGpu ? undefined : 0,
      warmup: false,
    });
    blank = await next.saveSlotState();
    if (isOnGpu && !isGpuProven) {
      isGpuProven = await canCount(next);
      if (!isGpuProven) throw new Error("the GPU computes nonsense");
    }
  } catch (error) {
    await next?.exit();
    throw new Error(`Nie udało się wczytać modelu: ${textOf(error)}`);
  }
  engine = next;
}

// Some errors of wllama are bare texts.
const textOf = (error) => error?.message ?? String(error);

// Answers a rendered prompt. `isFinished`: the model ended the answer itself.
// `timings` are those of llama.cpp. Null when it was stopped.
export async function write(file, prompt, sampling) {
  writing = new AbortController();
  return answer(file, prompt, sampling, writing.signal);
}

// The next answer is not disturbed by it.
export function stop() {
  writing?.abort();
}

async function answer(file, prompt, sampling, signal) {
  await load(file);
  if (signal.aborted) return null;
  try {
    // wllama contains the server of llama.cpp. It saves the state of the last
    // prompt when the next one comes, which adds up to half a gigabyte. A blank
    // one is not saved.
    await engine.restoreSlotState(blank);
    const { choices: [{ text, finish_reason: reason }], timings } = await engine.createCompletion({
      ...sampling,
      prompt,
      // The steps of mail-llm, in its order, and nothing kept of the last prompt.
      samplers: ["penalties", "top_k", "top_p", "temperature"],
      cache_prompt: false,
      abortSignal: signal,
    });
    return { text, isFinished: reason === "stop", timings };
  } catch (error) {
    if (signal.aborted) return null;
    if (textOf(error).includes("exceeds the available context size")) {
      throw new Error("Tekst jest za długi dla modelu.");
    }
    // It has crashed, and nothing more will come of it.
    await leaveEngine();
    if (!usesGpu) throw new Error(`Model przerwał pracę: ${textOf(error)}`);
    usesGpu = false;
    return answer(file, prompt, sampling, signal);
  }
}

// Frees the memory.
export async function release() {
  await leaveEngine();
  isGpuBusy = false;
}

async function leaveEngine() {
  const last = engine;
  engine = undefined;
  await last?.exit();
}
