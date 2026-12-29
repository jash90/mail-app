// Keeps the files of the app, so that it starts without a network. build.sh
// writes a hash of all of them into it: a new build is a new worker with a
// cache of its own, and its files never mix with those of another one.
const PREFIX = "mail ";
const CACHE = PREFIX + "BUILD_ID";
const PAGE = new URL("./", self.registration.scope).href;
const FOLDER = new URL("BUILD_ID/", PAGE).href;
// model.js adds the files of wllama when the user wants a model.
const FILES = ["app.js", "mail.js", "mail_bg.wasm", "model.js", "model-store.js", "sha256.js"]
  .map((name) => FOLDER + name);

self.addEventListener("install", (event) => {
  const requests = [PAGE, ...FILES].map((url) => new Request(url, { cache: "no-cache" }));
  event.waitUntil(caches.open(CACHE).then((cache) => cache.addAll(requests)));
});

// Runs when no tab uses the files of the build before this one any more.
self.addEventListener("activate", (event) => {
  event.waitUntil(caches.keys().then((names) => Promise.all(
    names
      .filter((name) => name.startsWith(PREFIX) && name !== CACHE)
      .map((name) => caches.delete(name)),
  )));
  // The tab of the very first visit counts too: its model has to go on without
  // a network.
  event.waitUntil(self.clients.claim());
});

self.addEventListener("fetch", (event) => {
  const { request } = event;
  if (request.mode === "navigate") {
    event.respondWith(newestPage(request));
  } else if (request.url.startsWith(FOLDER)) {
    event.respondWith(kept(request.url).then((file) => file ?? fetch(request)));
  }
});

// The page names the files that belong to it, so the newest one brings the
// newest app at once. It is all that has to come from the network each time. A
// bad line may keep it waiting for minutes, so the kept one steps in.
async function newestPage(request) {
  const page = await kept(PAGE);
  try {
    const newest = await fetch(request, page && { signal: AbortSignal.timeout(3000) });
    if (newest.status < 500 || !page) return newest;
  } catch (error) {
    if (!page) throw error;
  }
  return page;
}

async function kept(url) {
  return (await caches.open(CACHE)).match(url);
}
