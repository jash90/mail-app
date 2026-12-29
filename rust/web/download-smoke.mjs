// Downloads a small file in place of a model, over good and bad lines. Part of
// model-smoke.mjs.

import { createHash, randomBytes } from "node:crypto";
import fs from "node:fs";
import path from "node:path";
import {
  bridgeOf, download, isInstalled, remove, same, serveModel, stored,
} from "./model-tools.mjs";
import { check, firstFrame, serve, until } from "./smoke-tools.mjs";

let builtOne;
let temporary;

export async function checkDownloads(browser, site, folder) {
  [builtOne, temporary] = [site, folder];
  await theDownload(browser);
  await severalTabs(browser);
  await aSlowDevice(browser);
  await noNetworkAndNoSpace(browser);
  await tooOld(browser);
}

const sha256 = (bytes) => createHash("sha256").update(bytes).digest("hex");

const storedHash = (page, name) => page.evaluate(async (name) => {
  const folder = await (await navigator.storage.getDirectory()).getDirectoryHandle("cache");
  const file = await (await folder.getFileHandle(name)).getFile();
  const hash = await crypto.subtle.digest("SHA-256", await file.arrayBuffer());
  return new Uint8Array(hash).toHex();
}, name);

async function theHash(page) {
  const bytes = randomBytes(300);
  const hashes = await page.evaluate(async (bytes) => {
    const app = document.querySelector("script[type=module]").src;
    const { Sha256 } = await import(new URL("sha256.js", app));
    const all = Uint8Array.from(bytes);
    return Array.from({ length: all.length + 1 }, (_, length) => {
      const hash = new Sha256();
      for (let at = 0; at < length;) {
        const end = Math.min(length, at + 1 + Math.floor(Math.random() * 100));
        hash.update(all.subarray(at, end));
        at = end;
      }
      return hash.digest();
    });
  }, [...bytes]);
  const wrong = hashes.flatMap((hash, length) =>
    (hash === sha256(bytes.subarray(0, length)) ? [] : [length]));
  check("the hash is right for every length and in any pieces", same(wrong, []), wrong);
}

// The app with a store that is less patient than for a user, and with what else
// a test changes in it. Served from a copy, because Chrome lets no worker reach
// other servers whose script the test has intercepted.
async function openStore(browser, ...changes) {
  const site = fs.mkdtempSync(path.join(temporary, "site-"));
  fs.cpSync(builtOne, site, { recursive: true });
  const [folder] = fs.readdirSync(site).filter((name) => !name.includes("."));
  const store = path.join(site, folder, "model-store.js");
  let code = fs.readFileSync(store, "utf8");
  const hurry = [["[500, 1000, 2000, 4000, 8000]", "[10, 20, 30]"], ["30_000", "500"]];
  for (const [from, to] of [...hurry, ...changes]) {
    if (!code.includes(from)) throw new Error(`model-store.js has no ${from}`);
    code = code.replace(from, to);
  }
  fs.writeFileSync(store, code);

  const { address, hang } = await serve(site);
  const context = await browser.newContext();
  const page = await context.newPage();
  const requests = [];
  page.on("request", (request) => requests.push(request.url()));
  await page.goto(address);
  await firstFrame(page);
  return { address, hang, context, page, requests, bridge: await bridgeOf(page) };
}

async function theDownload(browser) {
  const content = randomBytes(5_000_321);
  const server = await serveModel(content);
  const file = {
    name: "small.gguf", url: server.url, bytes: content.length, sha256: sha256(content),
  };
  const { context, page, requests, bridge } = await openStore(browser);
  const isWhole = async () =>
    await isInstalled(bridge, file) && await storedHash(page, file.name) === file.sha256;

  await theHash(page);
  check("at first there is no model", !(await isInstalled(bridge, file)));
  check("nothing of it is loaded before the user asks",
    server.asked.length === 0 && !requests.some((url) => url.includes("wllama")), requests);

  const { isThere, progress } = await download(bridge, file);
  check("a download arrives whole", isThere === true && await isWhole());
  check("it tells how far it is", progress[0] === 0 && progress.at(-1) === file.bytes
    && progress.every((done, i) => i === 0 || done > progress[i - 1]), progress);
  check("it asked once and for everything", same(server.takeAsked(), [undefined]));
  const again = await download(bridge, file);
  check("a model that is there is not downloaded again",
    again.isThere === true && server.takeAsked().length === 0, again);
  await page.reload();
  await firstFrame(page);
  const reloaded = await bridgeOf(page);
  check("the model is still there after a reload", await isInstalled(reloaded, file));
  await remove(reloaded, file);
  check("deleting leaves nothing behind",
    !(await isInstalled(reloaded, file)) && same(await stored(page), {}), await stored(page));
  await remove(reloaded, file);
  check("deleting what is not there is no error", true);

  await interruptions({ page, server, file, bridge: reloaded });
  await context.close();
  server.close();
}

async function interruptions({ page, server, file, bridge }) {
  const isWhole = async () =>
    await isInstalled(bridge, file) && await storedHash(page, file.name) === file.sha256;
  const expect = async (what, faults, asked, isRight = ({ isThere }) => isThere === true) => {
    server.faults.push(...faults);
    const answer = await download(bridge, file);
    const requests = server.takeAsked();
    const isAsked = requests.length === asked.length
      && requests.every((range, i) => String(range).match(asked[i]));
    check(what, isRight(answer) && isAsked && (!answer.isThere || await isWhole()),
      { ...answer, requests, stored: await stored(page) });
    server.faults.length = 0;
    return answer;
  };
  const isError = (text) => ({ error }) => error?.includes(text);
  const [all, rest] = [/^undefined$/, /^bytes=\d{6,}-$/];
  const clean = () => remove(bridge, file);

  server.faults.push({ pace: 50_000 });
  const cancelled = await download(bridge, file, 1_000_000);
  const { [file.name]: part } = await stored(page);
  check("a cancelled download stops at once and keeps what it has",
    cancelled.isThere === false && cancelled.msToStop < 500 && part >= 1_000_000
    && part < file.bytes && !(await isInstalled(bridge, file)), { cancelled, part });
  server.takeAsked();
  const resumed = await expect("the next one goes on from there", [], [`^bytes=${part}-$`]);
  check("and says so from the start", resumed.progress[0] === part, resumed.progress);

  await clean();
  // More often than there are pauses: each new byte starts them again.
  await expect("a cut line is picked up where it broke, as often as it has to be",
    Array(5).fill({ bytes: 700_000, isCut: true }), [all, rest, rest, rest, rest, rest]);
  await clean();
  await expect("a line that falls silent as well", [{ bytes: 1_500_000 }], [all, rest]);
  await clean();
  await expect("a server without ranges sends everything again",
    [{ bytes: 1_500_000, isCut: true }, { hasNoRanges: true }], [all, rest]);
  await clean();
  await expect("a server that stays broken is given up, and the part is kept",
    [{ bytes: 1_500_000, isCut: true }, ...Array(4).fill({ status: 503 })],
    [all, rest, rest, rest], isError("HTTP 503"));
  await expect("so that the next attempt goes on", [], [rest]);
  await clean();
  await expect("a server that never sends anything new is given up as well",
    Array(9).fill({ hasNoRanges: true, bytes: 1_500_000, isCut: true }),
    [all, rest, rest, rest], isError("Brak połączenia"));
  await clean();
  await expect("a missing page is not asked for twice",
    [{ status: 404 }], [all], isError("HTTP 404"));
  await expect("nor is a server that is broken from the start",
    [{ status: 503 }], [all], isError("HTTP 503"));
  await expect("nor is a file that disappears on the way",
    [{ bytes: 1_500_000, isCut: true }, { status: 404 }], [all, rest], isError("HTTP 404"));
  await clean();
  await expect("a file of another size is refused before it comes",
    [{ extraBytes: 1 }], [all], isError("Plik modelu jest nieprawidłowy (5 MB zamiast ~5 MB)"));

  // What an older version of the app or a damaged disk may have left.
  const leave = (name, bytes) => page.evaluate(async ([name, bytes]) => {
    const root = await navigator.storage.getDirectory();
    const folder = await root.getDirectoryHandle("cache", { create: true });
    const writer = await (await folder.getFileHandle(name, { create: true })).createWritable();
    await writer.write(typeof bytes === "string" ? bytes : new Uint8Array(bytes));
    await writer.close();
  }, [name, bytes]);
  await clean();
  await leave(file.name, 2_000_000);
  await expect("a file with a wrong hash is thrown away",
    [], [/^bytes=2000000-$/], isError("uszkodzony"));
  check("and nothing of it is kept", same(await stored(page), {}), await stored(page));
  await leave(file.name, file.bytes);
  await expect("a whole file with a wrong hash is replaced", [], [all]);
  await clean();
  await leave(file.name, file.bytes + 1);
  await expect("a file that is too long is replaced", [], [all]);
  await clean();
  await leave(file.name, 2_000_000);
  await leave(`${file.name}.sha256`, "0".repeat(64));
  await expect("a file of another version is replaced", [], [all]);
  await page.evaluate(async (name) => {
    const root = await navigator.storage.getDirectory();
    await (await root.getDirectoryHandle("cache")).removeEntry(name);
  }, `${file.name}.sha256`);
  check("a file without a mark does not count", !(await isInstalled(bridge, file)));
  await expect("it is checked and not downloaded", [], []);
  await leave(`${file.name}.sha256`, "");
  await expect("nor is one whose mark was not finished", [], []);
  await leave(`${file.name}.sha256`, "0".repeat(64));
  check("nor does one with the mark of another version", !(await isInstalled(bridge, file)));
  await leave(`${file.name}.sha256`, file.sha256);
  await leave(file.name, 2_000_000);
  check("nor does one that is too short", !(await isInstalled(bridge, file)));

  await clean();
  server.faults.push({ pace: 100_000 });
  const both = await Promise.all([download(bridge, file), download(bridge, file)]);
  check("of two downloads at the same time one is refused",
    both.some(({ isThere }) => isThere === true)
    && both.some(({ error }) => error === "Ten model jest już pobierany."), both);
  await clean();
  server.takeAsked();
}

// What one tab does to a model that another one downloads or uses.
async function severalTabs(browser) {
  const content = randomBytes(5_000_321);
  const server = await serveModel(content);
  const file = {
    name: "small.gguf", url: server.url, bytes: content.length, sha256: sha256(content),
  };
  const { address, context, page, bridge, hang } = await openStore(browser);
  const openTab = async () => {
    const page = await context.newPage();
    await page.goto(address);
    await firstFrame(page);
    return { page, bridge: await bridgeOf(page) };
  };
  // The rest of a download whose page went away in the middle.
  const isResumed = async ({ isThere, progress: [start] }) => isThere === true
    && start > 100_000 && same(server.takeAsked().at(-1), `bytes=${start}-`);

  const closed = await openTab();
  server.faults.push({ pace: 50_000 });
  const lost = download(closed.bridge, file).catch(() => {});
  await until("a part of the file", async () => (await stored(page))[file.name] > 500_000);
  await closed.page.close();
  await lost;
  const next = await download(bridge, file);
  check("when its tab is closed, another one goes on with the download", await isResumed(next), next);

  const other = await openTab();
  await remove(other.bridge, file);
  server.faults.push({ pace: 50_000 });
  const cut = download(other.bridge, file).catch(() => {});
  await until("a part of the file", async () => (await stored(page))[file.name] > 500_000);
  await other.page.reload();
  await cut;
  other.bridge = await bridgeOf(other.page);
  const again = await download(other.bridge, file);
  check("so does the same one at once after a reload", await isResumed(again), again);

  // Reads it the way wllama does while it loads a model.
  await page.evaluate((name) => new Promise((isOpen) => {
    const read = async ({ data }) => {
      const folder = await (await navigator.storage.getDirectory()).getDirectoryHandle("cache");
      const file = await folder.getFileHandle(data);
      self.kept = await file.createSyncAccessHandle({ mode: "read-only" });
      postMessage("open");
    };
    window.reader = new Worker(URL.createObjectURL(new Blob([`onmessage = ${read}`])));
    window.reader.onmessage = isOpen;
    window.reader.postMessage(name);
  }), file.name);
  const refused = await remove(other.bridge, file).then(() => "", ({ message }) => message);
  check("a model that another tab reads cannot be deleted, not even half of it",
    refused.includes("Błąd pliku modelu") && await isInstalled(bridge, file), refused);
  await page.evaluate(() => window.reader.terminate());
  await until("the file to be free", () => remove(other.bridge, file).then(() => true));
  check("afterwards it can", same(await stored(page), {}), await stored(page));

  // wllama comes from the server of the app, which nobody has asked for it so far.
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  await page.evaluate(async () => {
    for (const name of await caches.keys()) {
      const cache = await caches.open(name);
      for (const { url } of await cache.keys()) if (url.includes("wllama")) await cache.delete(url);
    }
  });
  const fresh = await openTab();
  hang();
  const held = await download(fresh.bridge, file, file.bytes);
  check("a cancel is heard while the engine is still on its way",
    held.isThere === true && held.msToStop < 1000 && await isInstalled(bridge, file), held);
  await context.close();
  server.close();
}

// It thinks before it starts, and as it is slower than its line, it always has
// data waiting.
async function aSlowDevice(browser) {
  const server = await serveModel(Buffer.alloc(100_000_000));
  const { context, bridge } = await openStore(browser,
    ["navigator.storage.estimate?.()", "new Promise((next) => setTimeout(next, 300, {}))"],
    ["this.length += bytes.length;", `this.length += bytes.length;
    for (const end = performance.now() + bytes.length / 20_000; performance.now() < end;);`]);
  const file = { name: "large.gguf", url: server.url, bytes: server.size, sha256: "" };
  const hasty = await download(bridge, file, 0);
  check("a cancel is heard before anything was asked for",
    hasty.isThere === false && server.takeAsked().length === 0, hasty);
  const { isThere, msToStop } = await download(bridge, file, 5_000_000);
  check("a cancel is heard while there is always more to do",
    isThere === false && msToStop < 500, { isThere, msToStop });
  await context.close();
  server.close();
}

async function noNetworkAndNoSpace(browser) {
  const content = randomBytes(5_000_000);
  const server = await serveModel(content);
  const file = {
    name: "small.gguf", url: server.url, bytes: content.length, sha256: sha256(content),
  };
  const text = "Za mało miejsca. Model potrzebuje 5 MB wolnego miejsca.";

  const honest = await openStore(browser,
    ["navigator.storage.estimate?.()", "{ quota: 4_000_000, usage: 1_000_000 }"]);
  const refused = await download(honest.bridge, file);
  check("a model that cannot fit is refused before the download",
    refused.error === text && server.asked.length === 0, refused);
  await honest.context.close();

  // Chrome only finds out when the storage is full.
  const { address, context, page, bridge } = await openStore(browser);
  const usage = await page.evaluate(async () => {
    await navigator.serviceWorker.ready;
    return (await navigator.storage.estimate()).usage;
  });
  const devtools = await context.newCDPSession(page);
  const { origin } = new URL(address);
  for (const [what, room] of [["some", 3_000_000], ["no", -1]]) {
    await devtools.send("Storage.overrideQuotaForOrigin", { origin, quotaSize: usage + room });
    const full = await download(bridge, file);
    check(`with ${what} room left the download stops with the same words`,
      full.error === text, full);
    check("and gives the space back", same(await stored(page), {}), await stored(page));
  }
  await devtools.send("Storage.overrideQuotaForOrigin", { origin });

  server.close();
  const lost = await download(bridge, file);
  check("without a network the user learns it at once",
    lost.error === "Brak połączenia z serwerem. Sprawdź sieć i spróbuj ponownie."
    && lost.ms < 3000, lost);
  await context.close();
}

async function tooOld(browser) {
  const lacking = {
    "a private folder": "delete StorageManager.prototype.getDirectory",
    "what wllama is made of": "WebAssembly.validate = () => false",
  };
  for (const [what, code] of Object.entries(lacking)) {
    const { context, page, bridge, requests } = await openStore(browser);
    await page.evaluate(code);
    const file = { name: "small.gguf", url: "https://example.com/", bytes: 1, sha256: "" };
    const { error } = await download(bridge, file);
    check(`a browser without ${what} is told so before the download`,
      error?.startsWith("Ta przeglądarka nie obsługuje modelu.")
      && !(await isInstalled(bridge, file)) && !requests.includes(file.url), error);
    await context.close();
  }
}
