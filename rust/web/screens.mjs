// The real screens for the checks: where they paint what a person clicks or
// looks at, and how to walk through them. egui has no elements to ask. All
// places are CSS pixels, the sizes are those of crates/mail-app/src/views.

import { firstFrame, layer, mailIsGone, mailIsThere, twoFrames, until } from "./smoke-tools.mjs";

export const DESKTOP = { viewport: { width: 1000, height: 900 } };
export const PHONE = {
  viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, isMobile: true, hasTouch: true,
};

// The upper edge of the list, and what stands above a mail.
export const [LIST, HEADER] = [116, 88];
export const [DAY, LINE, TAB_BAR] = [42, 57, 49];

// The upper part of the mailbox that build.sh makes with --samples.
const MAIL = {
  Today: ["Plain text", "Hostile", "Meeting", "Code review", "Shop", "Photos", "Bank"],
  Yesterday: ["Library", "Newsletter", "Invoice"],
  "The day before": ["Offer", "Courier", "Tech weekly"],
};
export const COURIER_MAILS = 2;

// The headings and lines from the top, before the list is scrolled.
let top = LIST;
export const ROWS = Object.entries(MAIL).flatMap(([day, mails]) => [day, ...mails].map((name) => {
  const isDay = name in MAIL;
  const row = { name, isDay, top };
  top += isDay ? DAY : LINE;
  return { ...row, bottom: top };
}));
export const rowOf = (name) => ROWS.find((row) => row.name === name);
export const middleOf = ({ top, bottom }) => [180, (top + bottom) / 2];

export const isWide = (page) => page.viewportSize().width >= 840;

// The width of what stays when a thread opens beside it: the list and the tabs.
export function columnOf(page) {
  const { width } = page.viewportSize();
  return isWide(page) ? Math.min(420, Math.max(340, Math.round(width * 0.36))) : width;
}

// Left, top, right and bottom of the mail in an open thread.
export function mailAreaOf(page) {
  const { width, height } = page.viewportSize();
  return [isWide(page) ? columnOf(page) + 1 : 0, HEADER, width, height];
}

export const closeButtonOf = (page) => [page.viewportSize().width - 36, 36];
export const tabOf = (page, name) => [
  columnOf(page) * (name === "Summary" ? 0.75 : 0.25), page.viewportSize().height - TAB_BAR / 2,
];

// The card of the model in the Summary tab, while there is no summary.
export function cardOf(page) {
  const [left, right] = [16, columnOf(page) - 16];
  return {
    card: [left, 88, right, 152],
    progress: [right - 14 - 80, 128, right - 14, 132],
    cancel: [right - 37, 182],
  };
}

// ------------------------------------------------------------------ using it

// Where it is about noon now. In the first minutes of a day the demo mailbox
// looks different, because it never has mail from the future.
const hours = 12 - new Date().getUTCHours();
const timezoneId = `Etc/GMT${hours < 0 ? "+" : "-"}${Math.abs(hours)}`;

export async function openApp(browser, address, screen, prepare) {
  const context = await browser.newContext({ ...screen, timezoneId, locale: "en-US" });
  await context.route("https://example.com/**", (route) => route.fulfill({
    contentType: "text/html",
    body: "<title>Example</title><script>document.title += ' runs'</script>",
  }));
  if (prepare) await context.addInitScript(prepare);
  const page = await context.newPage();
  // What it wants from other servers, since the start.
  const strangers = [];
  page.on("request", (request) => {
    const url = request.url();
    if (!url.startsWith(address) && !/^(about|blob|data):/.test(url)) strangers.push(url);
  });
  return { page, context, strangers, complaints: await visit(page, address) };
}

// Returns what the console complains about from now on.
export async function visit(page, address) {
  const complaints = [];
  page.on("console", (message) => {
    if (["error", "warning"].includes(message.type())) complaints.push(message.text());
  });
  page.on("pageerror", (error) => complaints.push(error.message));
  await page.goto(address);
  await firstFrame(page);
  return complaints;
}

export async function openThread(page, name, press = (at) => page.mouse.click(...at)) {
  await press(middleOf(rowOf(name)));
  await mailIsThere(page);
}

export async function closeThread(page) {
  await page.mouse.click(...closeButtonOf(page));
  await mailIsGone(page);
}

export async function selectTab(page, name) {
  await page.mouse.click(...tabOf(page, name));
  await twoFrames(page);
}

// Waits until nothing has moved for a while: a list coasts to its end, on a busy
// machine with few frames. The mouse has to stay on it that long. Afterwards it
// goes where nothing reacts to it.
export async function stillPicture(page) {
  await standsStill(page);
  await page.mouse.move(columnOf(page) - 3, 20);
  return standsStill(page);
}

function standsStill(page) {
  let last;
  let since;
  return until("the window to stand still", async () => {
    await twoFrames(page);
    const next = await page.screenshot();
    if (!last?.equals(next)) since = Date.now();
    last = next;
    return Date.now() - since > 300 && next;
  });
}

// egui gets the new size a frame later, and until then a click goes astray.
export async function resize(page, width, height) {
  await page.setViewportSize({ width, height });
  await until("the window to follow", () => page.evaluate(() => {
    const canvas = document.querySelector("canvas");
    return canvas.width === Math.round(innerWidth * devicePixelRatio)
      && canvas.height === Math.round(innerHeight * devicePixelRatio);
  }));
  await twoFrames(page);
}

export const isReading = async (page) => (await layer(page)).isShown;
