// Downloads a model into the built app and lets it write, in the installed
// Google Chrome and through web/model.js, without the screens:
//   web/build.sh
//   node web/model-smoke.mjs
//     only checks the download, with a small file
//   node web/model-smoke.mjs --model folder/Qwen3.5-0.8B-Q4_K_M.gguf
//     goes on with a model from this disk. The small one is enough for the code,
//     Qwen3.5-2B-Q4_K_M.gguf is the one that the app offers. Any of models.rs will do.
//   node web/model-smoke.mjs --model Qwen3.5-0.8B-Q4_K_M.gguf --huggingface
//     takes it from its real address
// --site folder: another build than the one of build.sh.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { checkDownloads } from "./download-smoke.mjs";
import {
  bridgeOf, download, isInstalled, remove, same, serveModel, stored,
} from "./model-tools.mjs";
import {
  builtSite, check, finish, firstFrame, launch, launchWith, serve, until,
} from "./smoke-tools.mjs";

const { values: options } = parseArgs({
  options: {
    model: { type: "string" },
    huggingface: { type: "boolean", default: false },
    site: { type: "string", default: builtSite },
  },
});

// The entry in mail_app_core::models with this file.
function modelOf(fileName) {
  const source = fs.readFileSync(
    new URL("../crates/mail-app-core/src/models.rs", import.meta.url), "utf8",
  ).replaceAll(/\\\n\s*/g, "");
  const model = source.split("ModelFile = ModelFile {").find((it) => it.includes(`"${fileName}"`));
  if (!model) throw new Error(`models.rs has no ${fileName}`);
  const field = (key) => new RegExp(`\\b${key}: "?([^",]+)`).exec(model)[1];
  return {
    name: field("file_name"),
    url: field("url"),
    bytes: Number(field("bytes").replaceAll("_", "")),
    sha256: field("sha256"),
  };
}
const SAMPLING = {
  temperature: 0.2, top_p: 0.9, top_k: 20, repeat_penalty: 1, seed: 11, max_tokens: 256,
};
// What mail_kernel::chat renders for it.
const promptOf = (mail) => "<|im_start|>system\nSummarize the email in max 500 characters. "
  + "If the email is in Polish, summarize in Polish. Otherwise summarize in English. "
  + `Be concise and informative.<|im_end|>\n<|im_start|>user\n${mail}<|im_end|>\n`
  + "<|im_start|>assistant\n<think>\n\n</think>\n\n";
const INVOICE = promptOf("Subject: Faktura VAT nr FT/0118 – usługi hostingowe\n"
  + "Content: Dzień dobry, w załączeniu faktura VAT nr FT/0118 za usługi hostingowe. "
  + "Kwota do zapłaty: 123,00 zł brutto Termin płatności: 14 dni Pozdrawia…");
// What mail-llm counts. Control tokens that are read as plain text make more.
const INVOICE_TOKENS = 120;

const isRight = ({ answer }) => answer?.isFinished === true
  && answer.text.includes("FT/0118") && answer.text.includes("123,00")
  && answer.timings.prompt_n === INVOICE_TOKENS;

// Stops after `stopAfter` milliseconds, if there is such a number.
const write = (bridge, file, prompt, { stopAfter, ...sampling } = {}) => bridge.evaluate(
  async (it, { file, prompt, sampling, stopAfter }) => {
    const start = performance.now();
    let stopped;
    if (stopAfter !== undefined) {
      setTimeout(() => {
        stopped = performance.now();
        it.stop();
      }, stopAfter);
    }
    const answer = await it.write(file, prompt, sampling)
      .then((answer) => ({ answer }), ({ message }) => ({ error: message }));
    const end = performance.now();
    return { ...answer, ms: end - start, msToStop: end - stopped };
  },
  { file, prompt, sampling: { ...SAMPLING, ...sampling }, stopAfter },
);

function tellSpeed(what, { text, timings }) {
  const { prompt_ms: reading, predicted_ms: writing, predicted_n: tokens } = timings;
  console.log(`        ${what}: first text after ${Math.round(reading + writing / tokens)} ms, `
    + `then ${Math.round([...text].length * 1000 / writing)} characters a second`);
}

async function open(context, address, prepare, value) {
  const page = await context.newPage();
  if (prepare) await page.addInitScript(prepare, value);
  const complaints = [];
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type())) complaints.push(message.text());
  });
  const requests = [];
  page.on("request", (request) => requests.push(request.url()));
  await page.goto(address);
  await firstFrame(page);
  return { page, complaints, requests, bridge: await bridgeOf(page) };
}

// ------------------------------------------------------------- with a network

async function writing({ page, bridge, complaints }, file) {
  const { isThere, error, ms } = await download(bridge, file);
  check("the model arrives", isThere === true, error);
  console.log(`        ${Math.round(file.bytes / ms / 1000)} MB a second, hash included`);

  const start = performance.now();
  await bridge.evaluate((it, file) => it.load(file), file);
  console.log(`        loaded in ${Math.round(performance.now() - start)} ms`);
  const frames = await watchFrames(page);
  const first = await write(bridge, file, INVOICE);
  const longest = await frames.stop();
  check("it summarizes a mail", isRight(first), first);
  if (!first.answer) throw new Error("the model does not write");
  tellSpeed("as it is", first.answer);
  console.log(`        ${first.answer.text}`);
  check("the page goes on drawing meanwhile", longest < 100, longest);

  const again = async (what) => {
    const { answer, error } = await write(bridge, file, INVOICE);
    check(what, answer?.text === first.answer.text, answer ?? error);
  };
  await again("the same prompt gives the same text");
  const cut = await write(bridge, file, INVOICE, { max_tokens: 5 });
  check("an answer that is cut off is marked", cut.answer?.isFinished === false, cut);

  const reading = await write(bridge, file, promptOf("Faktura za prąd. ".repeat(290)),
    { stopAfter: 100 });
  // Reading all of it takes about seven seconds.
  check("it can be stopped while it reads",
    reading.answer === null && reading.msToStop < 3000, reading);
  const halfway = await write(bridge, file, INVOICE, { stopAfter: first.ms / 2 });
  check("and while it writes", halfway.answer === null && halfway.msToStop < 1000, halfway);
  await again("the next answer knows nothing of it");
  await bridge.evaluate((it) => it.release());
  const loading = await write(bridge, file, INVOICE, { stopAfter: 50 });
  check("it can be stopped while it loads", loading.answer === null, loading);
  await again("after a release it loads again");
  const memory = await megabytesOf(page);
  for (let i = 0; i < 6; i += 1) {
    await write(bridge, file, promptOf(`${i} ${"Faktura za prąd. ".repeat(40)}`), { max_tokens: 5 });
  }
  const growth = await megabytesOf(page) - memory;
  check("many mails take no more memory than one", growth < 50, growth);
  check("nothing complained in the console", complaints.length === 0, complaints);
  const long = await write(bridge, file, promptOf("Faktura za prąd. ".repeat(600)));
  check("a mail that is too long is refused with a text for the user",
    long.error === "Tekst jest za długi dla modelu.", long);
  await again("which does not harm the model");
  await bridge.evaluate((it) => it.release());
}

const megabytesOf = (page) => page.evaluate(async () =>
  (await performance.measureUserAgentSpecificMemory()).bytes / 2 ** 20);

// Finds the longest time between two frames.
async function watchFrames(page) {
  const frames = await page.evaluateHandle(() => {
    const frames = { last: performance.now(), longest: 0, isOver: false };
    const next = (now) => {
      frames.longest = Math.max(frames.longest, now - frames.last);
      frames.last = now;
      if (!frames.isOver) requestAnimationFrame(next);
    };
    requestAnimationFrame(next);
    return frames;
  });
  return {
    stop: () => frames.evaluate((frames) => {
      frames.isOver = true;
      return frames.longest;
    }),
  };
}

// ------------------------------------------------- what may happen meanwhile

// Runs in the page before everything else and notes which engines it starts.
function noteEngines() {
  window.engines = [];
  const Real = Blob;
  globalThis.Blob = class extends Real {
    constructor(parts, options) {
      super(parts, options);
      const script = String(parts?.[0]);
      if (!script.startsWith("const RUN_OPTIONS")) return;
      window.engines.push(script.includes("requestAdapter:async()=>null") ? "CPU" : "GPU");
    }
  };
}
const enginesOf = (page) => page.evaluate(() => window.engines.splice(0));

async function severalTabs(context, address, file) {
  const [one, other] = [
    await open(context, address, noteEngines), await open(context, address, noteEngines),
  ];
  const both = () => Promise.all([one, other].map(({ bridge }) => write(bridge, file, INVOICE)));
  await both();
  const answers = await both();
  check("two tabs write at the same time", answers.every(isRight), answers);
  await other.bridge.evaluate((it) => it.release());
  await enginesOf(one.page);
  await enginesOf(other.page);

  // The other tab has the model in memory, so the file may go.
  await remove(other.bridge, file);
  check("a model in memory writes on when another tab deletes its file",
    isRight(await write(one.bridge, file, INVOICE)));
  await one.bridge.evaluate((it) => it.release());
  const missing = `Nie udało się wczytać modelu: brak pliku ${file.name}`;
  const gone = await write(one.bridge, file, INVOICE);
  check("after that there is a text for the user", gone.error === missing, gone);

  // As if another tab had begun to download it again.
  await one.page.evaluate(async (name) => {
    const folder = await (await navigator.storage.getDirectory()).getDirectoryHandle("cache");
    const writer = await (await folder.getFileHandle(name, { create: true })).createWritable();
    await writer.write(new Uint8Array(1_000_000));
    await writer.close();
  }, file.name);
  const part = await write(one.bridge, file, INVOICE);
  check("a part of the file is as good as none",
    part.error === missing && same(await enginesOf(one.page), []), part);
  await remove(one.bridge, file);
  await download(one.bridge, file);
  const answer = await write(one.bridge, file, INVOICE);
  const engines = await enginesOf(one.page);
  check("the GPU is not blamed for a file that was missing",
    isRight(answer) && same(engines, ["GPU"]), { answer, engines });

  // llama.cpp refuses a call. wllama then throws a bare text.
  await one.bridge.evaluate((it) => it.release());
  await one.page.close();
  const refused = await open(context, address, takeAway, `if (!globalThis.document) {
    const send = self.postMessage.bind(self);
    let isRefusing = false;
    new BroadcastChannel("refuse").onmessage = () => { isRefusing = true; };
    self.postMessage = (data, transfer) => {
      if (!isRefusing || !(data?.result instanceof Uint8Array)) return send(data, transfer);
      isRefusing = false;
      return send({ callbackId: data.callbackId, err: 'Action "completion" failed' });
    };
  }`);
  await refused.bridge.evaluate((it, file) => it.load(file), file);
  await refused.page.evaluate(() => new Promise((sent) => {
    new BroadcastChannel("refuse").postMessage("the next call");
    setTimeout(sent, 300);
  }));
  const second = await write(refused.bridge, file, INVOICE);
  check("a call that fails is tried again with a new engine", isRight(second), second);
  await refused.page.close();
  await other.page.close();
}

// After the GPU process has died a second time Chrome gives a page no graphics
// any more, and then the app shows nothing at all. All tabs start again.
async function aCrash(context, address, file) {
  const { page, bridge } = await open(context, address, noteEngines);
  await bridge.evaluate((it, file) => it.load(file), file);
  check("the model starts on the GPU", same(await enginesOf(page), ["GPU"]));
  const reload = page.waitForEvent("load");
  const devtools = await context.newCDPSession(page);
  devtools.send("Browser.crashGpuProcess").catch(() => {});
  await reload;
  await firstFrame(page);
  const next = await bridgeOf(page);
  const answer = await write(next, file, INVOICE);
  const engines = await enginesOf(page);
  check("after a crash of the GPU the page starts again and the model leaves the GPU alone",
    isRight(answer) && same(engines, ["CPU"]), { answer, engines });
  if (answer.answer) tellSpeed("after a crash", answer.answer);
  await page.close();
}

// Runs in the page before everything else and puts the same code before the
// scripts of all workers that wllama makes, so that nobody finds what is gone.
function takeAway(code) {
  (0, eval)(code);
  const Real = Blob;
  globalThis.Blob = class extends Real {
    constructor(parts, options) {
      const isScript = options?.type === "text/javascript";
      super(isScript ? [`${code};\n`, ...parts] : parts, options);
    }
  };
}

const NO_GPU = "delete (globalThis.Navigator ?? WorkerNavigator).prototype.gpu";
const LACKING = {
  "without WebGPU": NO_GPU,
  "without WebGPU and isolation": `${NO_GPU}; delete globalThis.SharedArrayBuffer`,
  "without JSPI": "delete WebAssembly.Suspending; delete WebAssembly.promising",
  "with a broken GPU":
    "if (globalThis.GPUAdapter) GPUAdapter.prototype.requestDevice = () => Promise.reject()",
  // Safari 27 is like that: no error, only nonsense.
  "with a GPU that computes nonsense": `if (globalThis.GPUQueue) {
    const write = GPUQueue.prototype.writeBuffer;
    let uploads = 0;
    GPUQueue.prototype.writeBuffer = function (buffer, offset, data, start = 0, size) {
      const length = size ?? data.byteLength;
      if (length > 100_000) uploads += 1;
      if (length < 100_000 || uploads % 3 > 0) write.call(this, buffer, offset, data, start, size);
      else write.call(this, buffer, offset, new Uint8Array(length).fill(85));
    };
  }`,
};

async function weakBrowsers(context, address, file) {
  const isOwn = (url) => /^(blob|data):/.test(url) || url.startsWith(address);
  for (const [what, code] of Object.entries(LACKING)) {
    const { page, bridge, requests } = await open(context, address, takeAway, code);
    const { answer, error } = await write(bridge, file, INVOICE);
    check(`it writes ${what}`, isRight({ answer }), answer ?? error);
    check("with nothing from another server", requests.every(isOwn), requests);
    if (answer) tellSpeed(what, answer);
    await page.close();
  }

  const { page, bridge } = await open(context, address, takeAway, `if (globalThis.GPUAdapter) {
    const request = GPUAdapter.prototype.requestDevice;
    GPUAdapter.prototype.requestDevice = async function (...options) {
      const device = await request.apply(this, options);
      new BroadcastChannel("lost").onmessage = () => device.destroy();
      return device;
    };
  }`);
  await bridge.evaluate((it, file) => it.load(file), file);
  const answer = write(bridge, file, INVOICE);
  await page.evaluate(() => new Promise((sent) => setTimeout(() => {
    new BroadcastChannel("lost").postMessage("now");
    sent();
  }, 200)));
  check("when the GPU is lost on the way the processor takes over",
    isRight(await answer), await answer);
  await page.close();
}

// ---------------------------------------------------------- without a network

async function offline({ page, bridge }, file) {
  check("in a new browser without a network the model is still there",
    await isInstalled(bridge, file));
  const answer = await write(bridge, file, INVOICE);
  check("and writes", isRight(answer), answer);
  await remove(bridge, file);
  check("a model in use can be deleted",
    !(await isInstalled(bridge, file)) && same(await stored(page), {}), await stored(page));
  const gone = await write(bridge, file, INVOICE);
  check("without its file there is a text for the user",
    gone.error === `Nie udało się wczytać modelu: brak pliku ${file.name}`, gone);
}

// The user opens a newer build of the app once while there is a network.
async function anUpdate(site, profile, address, file) {
  const [old] = fs.readdirSync(site).filter((name) => !name.includes("."));
  const next = "0".repeat(old.length);
  fs.renameSync(path.join(site, old), path.join(site, next));
  for (const place of ["index.html", "sw.js"].map((name) => path.join(site, name))) {
    fs.writeFileSync(place, fs.readFileSync(place, "utf8").replaceAll(old, next));
  }
  const { stop } = await serve(site, new URL(address).port);
  const browser = await launchWith(profile);
  const { page, bridge } = await open(browser, address);
  check("after an update of the app the model is still there", await isInstalled(bridge, file));
  await until("the files of the new build", () => page.evaluate(async (next) => {
    const cache = await caches.open(`mail ${next}`);
    const isKept = async (name) => Boolean(await cache.match(`./${next}/${name}`));
    return await isKept("mail_bg.wasm") && await isKept("wllama/index.js");
  }, next));
  await browser.close();
  await stop();
}

async function theModel(folder) {
  const file = modelOf(path.basename(options.model));
  const source = options.huggingface ? undefined : await serveModel(options.model);
  if (source) file.url = source.url;
  const site = path.join(folder, "site");
  fs.cpSync(options.site, site, { recursive: true });
  const { address, stop } = await serve(site);
  const profile = path.join(folder, "profile");
  const browser = await launchWith(profile);
  const firstVisit = await open(browser, address);
  await writing(firstVisit, file);
  await severalTabs(browser, address, file);
  await weakBrowsers(browser, address, file);
  source?.close();
  await stop();
  const answer = await write(firstVisit.bridge, file, INVOICE);
  check("when the network goes away the tab of the first visit loads it again",
    isRight(answer), answer);
  await aCrash(browser, address, file);
  await browser.close();
  await anUpdate(site, profile, address, file);
  await offline(await open(await launchWith(profile), address), file);
}

// ---------------------------------------------------------------------------

// Holds what the browsers of the test keep.
const temporary = fs.mkdtempSync(path.join(os.tmpdir(), "mail-model-"));
let problem;
try {
  await checkDownloads(await launch(1, true), options.site, temporary);
  if (options.model) await theModel(temporary);
} catch (error) {
  problem = error;
}
// Comes last, so it runs when the browsers are gone and write nothing more.
process.on("exit", () => fs.rmSync(temporary, { recursive: true, force: true }));
finish(problem);
