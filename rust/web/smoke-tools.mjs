// What all checks need to drive the app: the server, Chrome, and eyes for what
// egui paints and for what stands in the frame of a mail.

import { spawn } from "node:child_process";
import { once } from "node:events";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { chromium } from "playwright-core";

const root = fileURLToPath(new URL("..", import.meta.url));
// Where build.sh puts the app, without and with --samples.
export const builtSite = path.resolve(root, process.env.CARGO_TARGET_DIR ?? "target/web", "site");
export const builtSamples = `${builtSite}-samples`;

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
export const launch = (scale, headless, args = []) => chromium.launch({
  channel: "chrome",
  headless,
  args: [`--force-device-scale-factor=${scale}`, ...args],
});

// One that keeps what the app stores in a folder, like the browser of a user.
export const launchWith = (profile, screen = {}) => chromium.launchPersistentContext(profile, {
  channel: "chrome",
  headless: true,
  args: [`--force-device-scale-factor=${screen.deviceScaleFactor ?? 1}`],
  ...screen,
});

export const pause = (ms) => new Promise((next) => setTimeout(next, ms));

export async function until(what, probe, patience = 20_000) {
  for (const end = Date.now() + patience; Date.now() < end; await pause(30)) {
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

// Eyes for pictures, with the help of a page that is not the app.
export async function openEyes(browser) {
  const reader = await browser.newPage();
  await reader.evaluate(() => {
    window.pixelsOf = async (data) => {
      const file = await (await fetch(`data:image/png;base64,${data}`)).blob();
      const image = await createImageBitmap(file);
      const context = new OffscreenCanvas(image.width, image.height).getContext("2d");
      context.drawImage(image, 0, 0);
      return context.getImageData(0, 0, image.width, image.height);
    };
  });
  return {
    // `lit` and `bright` are shares of all pixels, `red` is the box around all
    // red ones. An area tells its brightest colour and how much of it is text,
    // that is brighter than all backgrounds.
    look: (picture, points = [], areas = []) => reader.evaluate(async ({ data, points, areas }) => {
      const { width, height, data: bytes } = await window.pixelsOf(data);
      const red = [Infinity, Infinity, -Infinity, -Infinity];
      let [lit, bright] = [0, 0];
      for (let i = 0; i < bytes.length; i += 4) {
        const [r, g, b] = [bytes[i], bytes[i + 1], bytes[i + 2]];
        if (Math.max(r, g, b) > 20) lit += 1;
        if (Math.min(r, g, b) > 200) bright += 1;
        if (r > 200 && g < 60 && b < 60) {
          const [x, y] = [(i / 4) % width, Math.floor(i / 4 / width)];
          red[0] = Math.min(red[0], x);
          red[1] = Math.min(red[1], y);
          red[2] = Math.max(red[2], x + 1);
          red[3] = Math.max(red[3], y + 1);
        }
      }
      const colour = ([x, y]) => {
        const start = (Math.floor(y) * width + Math.floor(x)) * 4;
        return [...bytes.slice(start, start + 3)];
      };
      const sum = ([r, g, b]) => r + g + b;
      const area = ([left, top, right, bottom]) => {
        let [text, brightest] = [0, [0, 0, 0]];
        for (let y = top; y < bottom; y += 1) {
          for (let x = left; x < right; x += 1) {
            const here = colour([x, y]);
            if (Math.max(...here) > 60) text += 1;
            if (sum(here) > sum(brightest)) brightest = here;
          }
        }
        return { text: text / (right - left) / (bottom - top), brightest: String(brightest) };
      };
      const all = width * height;
      return {
        lit: lit / all, bright: bright / all, red,
        colours: points.map(colour), areas: areas.map(area),
      };
    }, { data: picture.toString("base64"), points, areas }),

    // How many pixels of an area of one picture look different in another one,
    // where it may stand lower. The edges of letters are never quite the same.
    differences: (one, other, [left, top, right, bottom], lower = 0) => reader.evaluate(
      async ({ one, other, left, top, right, bottom, lower }) => {
        const [a, b] = await Promise.all([one, other].map(window.pixelsOf));
        let count = 0;
        for (let y = top; y < bottom; y += 1) {
          for (let x = left; x < right; x += 1) {
            const [i, j] = [(y * a.width + x) * 4, ((y + lower) * b.width + x) * 4];
            if ([0, 1, 2].some((k) => Math.abs(a.data[i + k] - b.data[j + k]) > 8)) count += 1;
          }
        }
        return count;
      },
      { one: one.toString("base64"), other: other.toString("base64"), left, top, right, bottom, lower },
    ),
  };
}
