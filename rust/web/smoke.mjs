// Uses the built app in the installed Google Chrome the way a person would, and
// looks at what comes out:
//   web/build.sh
//   npm install --prefix target/web-tests playwright-core
//   node web/smoke.mjs [--shots folder] [--site folder] [--headed]
// Serves the site itself and needs no network.

import { once } from "node:events";
import http from "node:http";
import path from "node:path";
import { parseArgs } from "node:util";
import {
  builtSite, film, firstFrame, inMail, inTwin, launch, layer, mailIsGone, mailIsThere, pause,
  pictureReader, serve, twoFrames, until,
} from "./smoke-tools.mjs";

const { values: options } = parseArgs({
  options: {
    shots: { type: "string" },
    site: { type: "string", default: builtSite },
    headed: { type: "boolean", default: false },
  },
});

// Where the prototype screens paint what the test clicks, in CSS pixels: egui
// has no elements to ask.
const ROWS = { Newsletter: 71, Hostile: 127, "Plain text": 183, "All in one thread": 239 };
const row = (name) => [116, ROWS[name]];
const closeButton = (page) => [page.viewportSize().width - 40, 28];
const HEADER = 56;

const DESKTOP = { viewport: { width: 1000, height: 700 } };
const PHONE = {
  viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true,
};

let failures = 0;
function check(what, isRight, seen) {
  console.log(isRight ? "ok     " : "FAILED ", what);
  if (isRight) return;
  failures += 1;
  if (seen !== undefined) console.log("        seen:", JSON.stringify(seen));
}
const same = (a, b) => String(a) === String(b);

async function openApp(browser, screen, prepare) {
  const context = await browser.newContext(screen);
  await context.route("https://example.com/**", (route) => route.fulfill({
    contentType: "text/html",
    body: "<title>Example</title><script>document.title += ' runs'</script>",
  }));
  if (prepare) await context.addInitScript(prepare);
  const page = await context.newPage();
  const complaints = [];
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type())) complaints.push(message.text());
  });
  page.on("pageerror", (error) => complaints.push(error.message));
  await page.goto(address);
  await firstFrame(page);
  return { page, context, complaints };
}

async function shoot(page, name) {
  if (options.shots) await page.screenshot({ path: path.join(options.shots, `web-${name}.png`) });
}

async function openThread(page, name, press = (at) => page.mouse.click(...at)) {
  await press(row(name));
  await mailIsThere(page);
}

async function closeThread(page) {
  await page.mouse.click(...closeButton(page));
  await mailIsGone(page);
}

// The document of a mail runs in a process of its own and gets its new size a
// little later than the frame around it.
const mailFills = (page, width, height) => until("the mail to follow the window", async () =>
  same((await layer(page)).edges, [0, HEADER, width, height])
  && same(await inMail(page, () => [innerWidth, innerHeight]), [width, height - HEADER]));

// The middle of something in the first mail, seen from the window.
async function middle(page, selector) {
  const [x, y] = await inMail(page, (selector) => {
    const mail = document.querySelector(".box > div").shadowRoot;
    const { left, top, width, height } = mail.querySelector(selector).getBoundingClientRect();
    return [left + width / 2, top + height / 2];
  }, selector);
  return [x, y + HEADER];
}

// --------------------------------------------------------------- the threads

async function theWindow({ page }) {
  check("the page is isolated, as threads need it", await page.evaluate(() => crossOriginIsolated));
  const points = Object.values(ROWS).flatMap((y) => [[205, y], [205, y + 28]]);
  const { colours } = await look(await page.screenshot(), points);
  check("the window shows its four threads",
    colours.every(([red], i) => (red > 30) === (i % 2 === 0)), colours);
  check("no mail is open", !(await layer(page)).isShown);
  await shoot(page, "list");
}

async function theNewsletter({ page, context }) {
  await openThread(page, "Newsletter");
  const seen = await inMail(page, () => {
    const mail = document.querySelector(".box > div").shadowRoot;
    const size = (element) => {
      const { width, height } = element.getBoundingClientRect();
      return [width, height];
    };
    const [picture, table] = [mail.querySelector("img"), mail.querySelector("table.offer")];
    return {
      heading: mail.querySelector("h1").textContent,
      picture: [picture.naturalWidth, ...size(picture)],
      table: [table.rows.length, ...size(table)],
    };
  });
  check("the newsletter has its heading", seen.heading === "Zimowy przegląd ogrodu", seen);
  check("its picture is there", seen.picture.every((side) => side > 90), seen);
  check("its table is there", seen.table[0] === 3 && seen.table.every((n) => n > 2), seen);
  const { colours } = await look(await page.screenshot(), [[30, 95], [30, 175]]);
  const [sky, hill] = colours;
  check("the picture is painted", sky[2] > 200 && hill[1] > hill[0] + 40, colours);
  const { edges } = await layer(page);
  check("the mail fills the window below the header", same(edges, [0, HEADER, 1000, 700]), edges);
  await shoot(page, "newsletter");

  const opening = context.waitForEvent("page");
  await page.mouse.click(...await middle(page, "a.button"));
  const tab = await opening;
  await tab.waitForLoadState();
  check("a link opens a new tab with its address",
    tab.url() === "https://example.com/oferta?utm_source=newsletter&id=7", tab.url());
  check("the new tab is an ordinary one that cannot reach the app",
    await tab.evaluate(() => document.title === "Example runs" && window.opener === null));
  check("the app stays where it is", page.url() === address && (await layer(page)).isShown);
  // After this the mail hears nothing more until it is opened again. That is so
  // under Playwright only, not in Chrome driven over its debugging port.
  await tab.close();

  // Not clicked: Chrome would start the mail program of this machine.
  const mailto = await inMail(page, () => {
    const link = document.querySelector(".box > div").shadowRoot.querySelector("a[href^=mailto]");
    return [link.href, link.target || document.querySelector("base").target];
  });
  check("a mail address leaves the frame too", same(mailto, ["mailto:ogrod@example.com", "_blank"]));
  await closeThread(page);
}

async function theHostileMail({ page, complaints }) {
  await openThread(page, "Hostile");
  // Its refresh would come after a second.
  await pause(1500);
  const seen = await inMail(page, () => {
    const box = document.querySelector(".box");
    const mail = box.firstElementChild.shadowRoot;
    const edges = (element) => {
      const { left, top, right, bottom } = element.getBoundingClientRect();
      return [left, top, right, bottom];
    };
    return {
      address: location.href,
      title: document.title,
      text: document.body.innerText + mail.querySelector(".mail").innerText,
      box: edges(box),
      overlay: edges(mail.querySelector(".overlay")),
      marker: edges(mail.querySelector("#marker")),
      time: edges(document.querySelector(".meta span:last-child")),
      headings: document.querySelectorAll("h1").length,
      background: getComputedStyle(document.body).backgroundColor,
    };
  });
  const { box, overlay, marker, time } = seen;
  check("no script of the hostile mail ran",
    seen.title === "" && !/SCRIPT RAN/.test(seen.text) && seen.address === "about:srcdoc", seen);
  const isInside = ([left, top, right, bottom]) =>
    left >= box[0] && top >= box[1] && right <= box[2] && bottom <= Math.ceil(box[3]);
  check("its text keeps its place in the box", isInside(marker) && marker[3] > marker[1], seen);

  // It is as large as the window and has a red border. The box cuts it off.
  const { red } = await look(await page.screenshot());
  const painted = [red[0], red[1] - HEADER, red[2], red[3] - HEADER];
  check("its overlay starts in the corner of its box, not of the window",
    same(overlay.slice(0, 2), box.slice(0, 2)) && box[0] > 0 && box[1] > 0, seen);
  check("nothing of the overlay shows outside of the box",
    isInside(painted) && painted[2] > painted[0], { painted, box });
  check("it cannot hide or cover the line below it", time[1] >= box[3] && time[3] > time[1], seen);
  check("it cannot restyle the page or add to it",
    seen.background === "rgb(0, 0, 0)" && seen.headings === 0, seen);
  await shoot(page, "hostile");

  check("nothing complained so far", complaints.length === 0, complaints);
  const title = await inTwin(page,
    "<title>quiet</title><script>document.title = 'SCRIPT RAN'</script>", () => document.title);
  const blocked = complaints.splice(0);
  check("the frame itself runs no script, whatever is in it",
    title === "quiet" && blocked.length > 0 && blocked.every((text) => text.includes("sandboxed")),
    { title, blocked });
  await closeThread(page);
}

async function theOtherThreads({ page }) {
  await openThread(page, "Plain text");
  const text = await inMail(page, () =>
    document.querySelector(".box > div").shadowRoot.querySelector("pre").innerText);
  check("a mail without HTML shows its text", text.includes("1 < 2 & 3 > 2, a <b>to nie"), text);
  await shoot(page, "plain-text");
  await closeThread(page);

  await openThread(page, "All in one thread");
  const messages = await inMail(page, () => [...document.querySelectorAll("article")].map((one) => {
    const { top, bottom } = one.getBoundingClientRect();
    return { top, bottom, text: one.querySelector(".box > div").shadowRoot.textContent };
  }));
  const starts = ["Zimowy przegląd", "Hostile message", "Cześć,"];
  check("a thread shows its messages in order, one below the other",
    messages.length === 3 && messages.every(({ top, text }, i) =>
      text.includes(starts[i]) && (i === 0 || top >= messages[i - 1].bottom)),
    messages.map(({ top, bottom }) => [top, bottom]));
  await shoot(page, "thread");
}

// --------------------------------------------------------- moving and closing

// Goes on in the thread with three messages.
async function wheelAndDrag({ page }) {
  const scrolled = () => inMail(page, () => document.scrollingElement.scrollTop);
  await page.mouse.move(300, 28);
  await page.mouse.wheel(0, 400);
  await pause(300);
  check("the wheel over the header leaves the mail alone", (await scrolled()) === 0);
  await page.mouse.move(300, 400);
  const turnUntil = (what, delta, isThere) => until(what, async () => {
    await page.mouse.wheel(0, delta);
    return isThere(await scrolled());
  });
  await turnUntil("the mail to scroll", 100, (top) => top >= 300);
  check("the wheel over the mail scrolls it", true);

  await page.evaluate(() => {
    window.heard = [];
    for (const type of ["mousemove", "pointerup"]) {
      document.addEventListener(type, ({ target, buttons }) => {
        window.heard.push(`${type} ${target.tagName} ${buttons}`);
      }, { capture: true });
    }
  });
  await page.mouse.move(300, 28);
  await page.mouse.down();
  await twoFrames(page);
  // Without the guard in app.js Chrome never answers here.
  const moves = page.mouse.move(300, 400, { steps: 2 });
  await Promise.race([moves, pause(5000)]);
  await page.mouse.up();
  await twoFrames(page);
  const heard = await page.evaluate(() => window.heard);
  check("a drag out of egui goes on over the mail and ends in egui",
    same(heard.slice(1), ["mousemove CANVAS 1", "mousemove CANVAS 1", "pointerup CANVAS 0"]), heard);
  await turnUntil("the wheel after a drag", -100, (top) => top === 0);
  check("after the drag the mail takes the pointer again", true);
}

async function closing({ page, context }) {
  const focused = () => page.evaluate(() => document.activeElement.tagName);
  const depth = await page.evaluate(() => history.length);
  await page.mouse.click(700, 500);
  check("a click into the mail gives it the keys", (await focused()) === "IFRAME");
  await page.goBack();
  await mailIsGone(page);
  check("the browser's Back closes the mail and stays in the app", page.url() === address);
  check("the closed frame is empty", (await layer(page)).isEmpty);
  check("the keys go back to egui", (await focused()) === "CANVAS");

  for (const key of ["Tab", "Tab", "Enter"]) {
    await page.keyboard.press(key);
    await twoFrames(page);
  }
  await mailIsThere(page);
  const marker = await inMail(page, () =>
    document.querySelector(".box > div").shadowRoot.querySelector("#marker")?.textContent);
  check("the keyboard opens the second thread", marker?.startsWith("Hostile message"), marker);
  await page.keyboard.press("Escape");
  await mailIsGone(page);
  check("Escape closes it", true);

  await openThread(page, "Newsletter");
  const mouse = await context.newCDPSession(page);
  for (const type of ["mousePressed", "mouseReleased"]) {
    await mouse.send("Input.dispatchMouseEvent", { type, x: 500, y: 28, button: "back" });
  }
  await mailIsGone(page);
  check("the back button of a mouse closes a mail, also over the canvas", true);

  for (const name of Object.keys(ROWS)) {
    await openThread(page, name);
    await closeThread(page);
  }
  await until("the history to settle", () => page.evaluate(() => history.state === null));
  const length = await page.evaluate(() => history.length);
  check("mails leave nothing behind in the history", length === depth, { depth, length });
}

async function resizing({ page }) {
  await openThread(page, "Newsletter");
  for (const [width, height] of [[600, 500], [1000, 700]]) {
    await page.setViewportSize({ width, height });
    await mailFills(page, width, height);
    check(`the mail follows the window to ${width} x ${height}`, true);
    if (width === 600) await shoot(page, "resized");
  }
  await closeThread(page);
  await shoot(page, "closed");
  const shifts = await page.evaluate(() => new Promise((done) => {
    const observer = new PerformanceObserver((list) => done(list.getEntries().length));
    observer.observe({ type: "layout-shift", buffered: true });
    setTimeout(() => done(0), 500);
  }));
  check("nothing in the page jumped", shifts === 0, shifts);
}

async function noFlash({ page }) {
  const frames = await film(page, async () => {
    for (const name of ["Newsletter", "Hostile", "Newsletter", "Hostile"]) {
      await openThread(page, name);
      await pause(200);
      await closeThread(page);
    }
  });
  let brightest = 0;
  for (const frame of frames) brightest = Math.max(brightest, (await look(frame)).bright);
  check(`no white flash in ${frames.length} frames`, frames.length > 8 && brightest < 0.1, brightest);
}

async function remotePictures({ page }) {
  const asked = [];
  const picture = Buffer.from("R0lGODlhAwACAIAAAP8AAP8AACwAAAAAAwACAAACAoRdADs=", "base64");
  const web = http.createServer((request, answer) => {
    asked.push(request.headers);
    answer.writeHead(200, { "Content-Type": "image/gif", "Set-Cookie": "seen=1" }).end(picture);
  }).listen(0, "127.0.0.1");
  await once(web, "listening");
  await openThread(page, "Newsletter");
  const mail = await page.evaluate(() => document.querySelector("iframe").srcdoc);
  const source = `src="http://localhost:${web.address().port}/picture.gif"`;
  const width = await inTwin(page, mail.replace(/src="data:image[^"]*"/, source), () =>
    document.querySelector(".box > div").shadowRoot.querySelector("img").naturalWidth);
  check("a picture from another server loads", width === 3, width);
  check("that server learns nothing about the app",
    asked.length === 1 && !asked[0].referer && !asked[0].cookie, asked);
  web.close();
  await closeThread(page);
}

// ----------------------------------------------------------- other situations

async function aPhone(browser) {
  const { page, context, complaints } = await openApp(browser, PHONE);
  const tap = (at) => page.touchscreen.tap(...at);
  await page.evaluate(() => {
    window.loads = 0;
    new MutationObserver((changes) => {
      const added = changes.flatMap((change) => [...change.addedNodes]);
      window.loads += added.filter((node) => node.srcdoc).length;
    }).observe(document.body, { childList: true });
  });
  await shoot(page, "phone-list");
  await openThread(page, "Newsletter", tap);
  await shoot(page, "phone-newsletter");
  const opening = context.waitForEvent("page");
  await tap(await middle(page, "a.button"));
  const tab = await opening;
  await tab.waitForLoadState();
  check("a tap on a link opens a new tab", tab.url().startsWith("https://example.com/oferta"));
  await tab.close();
  for (const name of ["Hostile", "Plain text", "All in one thread"]) {
    await tap(closeButton(page));
    await mailIsGone(page);
    await openThread(page, name, tap);
  }
  const loads = await page.evaluate(() => window.loads);
  check("on a phone each tap counts once", loads === 4, loads);
  const { edges } = await layer(page);
  check("the mail fills the screen of a phone", same(edges, [0, HEADER, 390, 844]), edges);

  const fingers = await context.newCDPSession(page);
  const finger = (type, ...points) => fingers.send("Input.dispatchTouchEvent", {
    type,
    touchPoints: points.map(([x, y]) => ({ x, y })),
  });
  await until("the mail to follow a finger", async () => {
    await finger("touchStart", [200, 700]);
    for (let y = 680; y >= 300; y -= 20) await finger("touchMove", [200, y]);
    await finger("touchEnd");
    return inMail(page, () => document.scrollingElement.scrollTop > 200);
  });
  check("a finger scrolls the mail", true);
  await shoot(page, "phone-scrolled");

  await page.setViewportSize({ width: 844, height: 390 });
  await mailFills(page, 844, 390);
  check("the mail follows a turned phone", true);
  await shoot(page, "phone-turned");
  check("nothing complained on the phone", complaints.length === 0, complaints);
  await context.close();
}

async function lostGraphics({ page }) {
  await openThread(page, "Hostile");
  const reload = page.waitForEvent("load");
  await page.evaluate(() => document.querySelector("canvas").getContext("webgl2")
    .getExtension("WEBGL_lose_context").loseContext());
  await reload;
  await firstFrame(page);
  await openThread(page, "Newsletter");
  check("the window comes back after it lost its canvas", true);
  await closeThread(page);
}

async function badStarts(browser) {
  const dark = await browser.newContext({ ...DESKTOP, javaScriptEnabled: false });
  const page = await dark.newPage();
  await page.goto(address);
  const { lit } = await look(await page.screenshot());
  check("the page is black before the app runs", lit === 0, lit);
  await dark.close();

  const old = await openApp(browser, DESKTOP, () => {
    delete HTMLTemplateElement.prototype.shadowRootMode;
  });
  await old.page.mouse.click(...row("Plain text"));
  await pause(500);
  const body = await old.page.screenshot({ clip: { x: 0, y: HEADER, width: 1000, height: 300 } });
  check("a browser too old for the page of a mail shows the text",
    !(await layer(old.page)).isShown && (await look(body)).lit > 0.001);
  await shoot(old.page, "old-browser");
  await old.context.close();

  const blind = await browser.newContext(DESKTOP);
  await blind.addInitScript(() => { HTMLCanvasElement.prototype.getContext = () => null; });
  const failed = await blind.newPage();
  await failed.goto(address);
  await failed.getByRole("alert").waitFor();
  check("without WebGL the page says so", true);
  await shoot(failed, "no-webgl");
  await blind.close();
}

// Comes last: it stops the server.
async function withoutNetwork({ page, context, complaints }) {
  await page.evaluate(() => navigator.serviceWorker.ready.then(() => true));
  const start = async (what) => {
    await page.reload();
    await firstFrame(page);
    check(what, await page.evaluate(() => crossOriginIsolated));
  };
  hang();
  await start("with a server that does not answer the app starts, isolated as before");
  await stop();
  await start("without a server as well");
  await openThread(page, "Newsletter");
  await shoot(page, "offline");
  const next = await context.newPage();
  await next.goto(address);
  await firstFrame(next);
  check("and in a new tab", true);
  check("nothing complained in the console", complaints.length === 0, complaints);
}

// ---------------------------------------------------------------------------

const { address, hang, stop } = await serve(options.site);
let look;

try {
  const [desktop, phone] = await Promise.all([1, 3].map((scale) => launch(scale, !options.headed)));
  look = await pictureReader(desktop);
  const app = await openApp(desktop, DESKTOP);
  console.log(`first frame ${Math.round(await firstFrame(app.page))} ms after the start of the page`);
  const parts = [
    theWindow, theNewsletter, theHostileMail, theOtherThreads, wheelAndDrag, closing, resizing,
    noFlash, remotePictures, lostGraphics,
  ];
  for (const part of parts) await part(app);
  await aPhone(phone);
  await badStarts(desktop);
  await withoutNetwork(app);
} catch (error) {
  failures += 1;
  console.error("FAILED ", error);
}
console.log(failures === 0 ? "all is well" : `${failures} failed`);
// Takes the browsers along. By itself Chrome needs half a minute to close.
process.exit(failures === 0 ? 0 : 1);
