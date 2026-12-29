// What smoke.mjs and model-smoke.mjs need to drive the app: the server, Chrome,
// and eyes for what egui paints and for what stands in the frame of a mail.

import { spawn } from "node:child_process";
import { once } from "node:events";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const root = fileURLToPath(new URL("..", import.meta.url));
// Where build.sh puts the app.
export const builtSite = path.resolve(root, process.env.CARGO_TARGET_DIR ?? "target/web", "site");

let failures = 0;
export function check(what, isRight, seen) {
  console.log(isRight ? "ok     " : "FAILED ", what);
  if (isRight) return;
  failures += 1;
  if (seen !== undefined) console.log("        seen:", JSON.stringify(seen));
}

export function finish(error) {
  if (error) {
    failures += 1;
    console.error("FAILED ", error);
  }
  console.log(failures === 0 ? "all is well" : `${failures} failed`);
  // Takes the browsers along. By itself Chrome needs half a minute to close.
  process.exit(failures === 0 ? 0 : 1);
}

export async function serve(site, port = 0) {
  const server = spawn("python3", [path.join(root, "web/serve.py"), "--port", String(port), site], {
    stdio: ["ignore", "pipe", "inherit"],
  });
  process.on("exit", () => server.kill("SIGKILL"));
  const address = String((await once(server.stdout, "data"))[0]).trim();
  // A server that hangs still takes requests, but nobody answers them.
  const hang = () => server.kill("SIGSTOP");
  const stop = async () => {
    server.kill("SIGKILL");
    await once(server, "exit");
  };
  return { address, hang, stop };
}

// eframe takes the size of its canvas in real device pixels, which an emulated
// scale does not change. So the whole browser gets the scale.
export const launch = (scale, headless) => chromium.launch({
  channel: "chrome",
  headless,
  args: [`--force-device-scale-factor=${scale}`],
});

// One that keeps what the app stores in a folder, like the browser of a user.
export const launchWith = (profile, args = []) => chromium.launchPersistentContext(profile, {
  channel: "chrome",
  headless: true,
  args,
});

export const pause = (ms) => new Promise((next) => setTimeout(next, ms));

export async function until(what, probe) {
  for (const end = Date.now() + 20_000; Date.now() < end; await pause(30)) {
    const answer = await probe().catch(() => undefined);
    if (answer) return answer;
  }
  throw new Error(`waited in vain for ${what}`);
}

export const firstFrame = (page) => until("the first frame", () => page.evaluate(() =>
  performance.getEntriesByName("first-contentful-paint")[0]?.startTime));

// A person is never faster than this, and egui counts on it: it finds the
// widget under a click in the frame before, and takes one Tab per frame.
export const twoFrames = (page) => page.evaluate(() => new Promise((done) => {
  requestAnimationFrame(() => requestAnimationFrame(done));
}));

// ----------------------------------------------------------- the open mail

// The frame of the app, as the page around it sees it.
export const layer = (page) => page.evaluate(() => {
  const frame = document.querySelector("iframe");
  const { left, top, right, bottom } = frame.getBoundingClientRect();
  return {
    isShown: getComputedStyle(frame).visibility === "visible",
    isEmpty: !frame.srcdoc,
    edges: [left, top, right, bottom],
  };
});

// Runs in the document of the mail. Scripts are off there, but not for the
// debugger behind `evaluate`. Locators would leave errors in the console.
export const inMail = (page, look, value) =>
  page.frames().find((frame) => frame.parentFrame()).evaluate(look, value);

export async function mailIsThere(page) {
  await until("the mail", async () => (await layer(page)).isShown && inMail(page, () =>
    document.readyState === "complete"
    && document.querySelector(".box")?.getBoundingClientRect().height > 0));
  // Chrome sends the pointer to a new frame only once it has seen it painted.
  await pause(100);
}

export async function mailIsGone(page) {
  await until("the list", async () => !(await layer(page)).isShown);
  await twoFrames(page);
}

// Shows a page of the test in a frame with the attributes of the app's own.
export async function inTwin(page, html, look) {
  const twin = await page.evaluateHandle((html) => new Promise((loaded) => {
    const twin = document.querySelector("iframe").cloneNode();
    twin.srcdoc = html;
    twin.addEventListener("load", () => loaded(twin), { once: true });
    document.body.append(twin);
  }), html);
  const answer = await (await twin.contentFrame()).evaluate(look);
  await twin.evaluate((element) => element.remove());
  return answer;
}

// ----------------------------------------------------------------- pictures

// Everything that Chrome paints while `act` goes on, at half the size.
export async function film(page, act) {
  const recorder = await page.context().newCDPSession(page);
  const frames = [];
  recorder.on("Page.screencastFrame", ({ data, sessionId }) => {
    frames.push(Buffer.from(data, "base64"));
    recorder.send("Page.screencastFrameAck", { sessionId }).catch(() => {});
  });
  await recorder.send("Page.startScreencast", { format: "png", maxWidth: 500, maxHeight: 350 });
  await act();
  await recorder.send("Page.stopScreencast");
  return frames;
}

// Measures pictures with the help of a page that is not the app. `lit` and
// `bright` are shares of all pixels, `red` is the box around all red ones.
export async function pictureReader(browser) {
  const reader = await browser.newPage();
  return (picture, points = []) => reader.evaluate(async ({ data, points }) => {
    const file = await (await fetch(`data:image/png;base64,${data}`)).blob();
    const image = await createImageBitmap(file);
    const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
    context.drawImage(image, 0, 0);
    const { data: bytes } = context.getImageData(0, 0, image.width, image.height);
    const red = [Infinity, Infinity, -Infinity, -Infinity];
    let [lit, bright] = [0, 0];
    for (let i = 0; i < bytes.length; i += 4) {
      const [r, g, b] = [bytes[i], bytes[i + 1], bytes[i + 2]];
      if (Math.max(r, g, b) > 20) lit += 1;
      if (Math.min(r, g, b) > 200) bright += 1;
      if (r > 200 && g < 60 && b < 60) {
        const [x, y] = [(i / 4) % image.width, Math.floor(i / 4 / image.width)];
        red[0] = Math.min(red[0], x);
        red[1] = Math.min(red[1], y);
        red[2] = Math.max(red[2], x + 1);
        red[3] = Math.max(red[3], y + 1);
      }
    }
    const colour = ([x, y]) => {
      const start = (y * image.width + x) * 4;
      return [...bytes.slice(start, start + 3)];
    };
    const all = bytes.length / 4;
    return { lit: lit / all, bright: bright / all, red, colours: points.map(colour) };
  }, { data: picture.toString("base64"), points });
}
