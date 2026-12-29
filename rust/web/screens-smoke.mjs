// Looks at the list, the tabs and the Summary tab without a model, and walks
// through them with Back and the keyboard. Part of smoke.mjs.

import {
  cardOf, closeThread, columnOf, COURIER_MAILS, isReading, LINE, LIST, mailAreaOf, openThread,
  resize, ROWS, rowOf, selectTab, stillPicture, TAB_BAR, tabOf,
} from "./screens.mjs";
import {
  check, inMail, layer, mailIsGone, mailIsThere, pause, twoFrames, until,
} from "./smoke-tools.mjs";

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);

// Colours of crates/mail-app/src/theme.rs that a person tells apart.
const WHITE = "255,255,255";
const [ZINC_300, ZINC_400, ZINC_800, ZINC_900] = [
  "212,212,216", "159,159,169", "39,39,42", "24,24,27",
];
const [ACCENT, INACTIVE] = ["129,140,248", "113,113,122"];
const RED_400 = "255,100,103";

let eyes;

export async function checkScreens(app, theEyes, shoot) {
  eyes = theEyes;
  await theList(app);
  await aReadMail(app);
  await aBundle(app, shoot);
  await backInTheWideWindow(app);
  await nothingJumped(app);
  await backInTheNarrowWindow(app, shoot);
  await noModel(app, shoot);
  await keysInAMail(app);
}

const listEnd = (page) => page.viewportSize().height - TAB_BAR;

// The places of the thin lines that begin a line of mail.
async function linesIn(page, picture) {
  const heights = Array.from({ length: listEnd(page) - LIST }, (_, y) => LIST + y);
  const { colours } = await eyes.look(picture, heights.map((y) => [2, y]));
  return heights.filter((_, i) => String(colours[i]) === ZINC_900);
}

// What stands in a row: at the left of the first and of the second line of
// text, and at the right.
async function textsIn(page, picture, { top, isDay }) {
  const right = columnOf(page) - 20;
  const areas = isDay
    ? [[20, top + 16, right - 60, top + 36], [right - 50, top + 16, right, top + 36]]
    : [
      [20, top + 7, 150, top + 31], [20, top + 31, right, top + 51],
      [right - 40, top + 7, right, top + 31],
    ];
  return (await eyes.look(picture, [], areas)).areas;
}

async function selectedTab(page, picture) {
  const icons = ["Inbox", "Summary"].map((name) => tabOf(page, name))
    .map(([x, y]) => [Math.round(x) - 16, Math.round(y) - 16, Math.round(x) + 16, Math.round(y) + 16]);
  const colours = (await eyes.look(picture, [], icons)).areas.map(({ brightest }) => brightest);
  if (same(colours, [ACCENT, INACTIVE])) return "Inbox";
  if (same(colours, [INACTIVE, ACCENT])) return "Summary";
  return colours;
}

// ----------------------------------------------------------------- the list

async function theList({ page }) {
  const picture = await stillPicture(page);
  const isInSight = ({ bottom }) => bottom <= listEnd(page);
  const lines = await linesIn(page, picture);
  const expected = ROWS.filter(({ isDay, top }) => !isDay && top < listEnd(page))
    .map(({ top }) => top);
  check("the list shows its mail in lines, with more room where a day begins",
    same(lines, expected), { lines, expected });

  const wrong = [];
  for (const row of ROWS.filter(isInSight)) {
    const texts = await textsIn(page, picture, row);
    const colours = texts.map(({ brightest, text }) => (text > 0 ? brightest : ""));
    // All of the first two days is unread.
    const right = row.isDay ? [ZINC_400, ""] : [WHITE, ZINC_400, ZINC_400];
    if (!same(colours, right)) wrong.push([row.name, colours]);
  }
  check("a day has a quiet heading, a mail its sender in bold, the subject and the time",
    wrong.length === 0, wrong);
  check("the tab of the inbox is marked", await selectedTab(page, picture) === "Inbox");
  check("beside the list there is nothing but an envelope",
    (await eyes.look(picture, [], [mailAreaOf(page)])).areas[0].brightest === ZINC_800);

  // The wheel moves the list. Its headings stay.
  await page.mouse.move(180, 400);
  await page.mouse.wheel(0, 100);
  const scrolled = await stillPicture(page);
  const [left, top, right, bottom] = [0, LIST, columnOf(page), listEnd(page)];
  check("the wheel scrolls the list and leaves the headings above it",
    await eyes.differences(scrolled, picture, [left, top, right, bottom - 100], 100) === 0
    && await eyes.differences(scrolled, picture, [0, 0, right, LIST]) === 0,
    await linesIn(page, scrolled));
  await page.mouse.move(180, 400);
  await page.mouse.wheel(0, -200);
  check("and brings it back",
    await eyes.differences(await stillPicture(page), picture, [left, top, right, bottom]) === 0);
}

async function aReadMail({ page }) {
  const row = rowOf("Plain text");
  await openThread(page, row.name);
  const picture = await stillPicture(page);
  const { colours } = await eyes.look(picture, [[5, row.top + 20], [5, rowOf("Hostile").top + 20]]);
  check("in a wide window the open mail stands beside the list, and its line is marked",
    same(colours.map(String), [ZINC_900, "0,0,0"])
    && same((await layer(page)).edges, mailAreaOf(page)), colours);
  await closeThread(page);
  const [sender] = await textsIn(page, await stillPicture(page), row);
  check("a mail that was read is not bold any more", sender.brightest === ZINC_300, sender);
}

// Several mails of one sender on one day share a line.
async function aBundle({ page }, shoot) {
  const down = 300;
  await page.mouse.move(180, 400);
  await page.mouse.wheel(0, down);
  const row = rowOf("Courier");
  const [top, bottom] = [row.top - down, row.bottom - down];
  const closed = await stillPicture(page);
  const { colours } = await eyes.look(closed, [[181, top + 19]]);
  check("a line for several mails says how many", String(colours[0]) === ZINC_800, colours);

  await page.mouse.click(180, (top + bottom) / 2);
  const open = await stillPicture(page);
  await shoot(page, "bundle");
  const [column, end] = [columnOf(page), listEnd(page)];
  const lower = COURIER_MAILS * LINE;
  check("a click opens it: what stands below makes room for its mails",
    await eyes.differences(closed, open, [0, LIST, column, bottom]) === 0
    && await eyes.differences(closed, open, [0, bottom, column, end - lower], lower) === 0,
    await linesIn(page, open));
  for (let i = 0; i < COURIER_MAILS; i += 1) {
    const first = bottom + i * LINE;
    const { areas: [margin, subject, rest] } = await eyes.look(open, [], [
      [0, first + 1, 35, first + LINE], [36, first + 18, column - 20, first + 40],
      [column - 60, first + 1, column - 20, first + LINE],
    ]);
    check(`its mail number ${i + 1} is a subject, set in from the others`,
      margin.text === 0 && subject.brightest === ZINC_400 && rest.text === 0,
      [margin, subject, rest]);
  }

  await page.mouse.click(180, bottom + LINE * 1.5);
  await mailIsThere(page);
  const text = await inMail(page, () => document.querySelector(".box > div").shadowRoot.textContent);
  check("a click on one of them opens that mail", text.includes("Twoja paczka jest w drodze"), text);
  await closeThread(page);
  await page.mouse.click(180, (top + bottom) / 2);
  check("another click closes it, and the list is as before",
    await eyes.differences(closed, await stillPicture(page), [0, 0, column, end]) === 0);
  await page.mouse.move(180, 400);
  await page.mouse.wheel(0, -2 * down);
  await stillPicture(page);
}

// --------------------------------------------------------------------- Back

// Goes one step back in the history of the browser.
async function goBack(page) {
  await page.goBack();
  await twoFrames(page);
}

const stateOf = async (page) =>
  [await selectedTab(page, await stillPicture(page)), await isReading(page)];

async function backInTheWideWindow({ page }) {
  await openThread(page, "Newsletter");
  await inMail(page, () => { document.isTheSame = true; });
  await selectTab(page, "Summary");
  check("a mail stays open beside the other tab", same(await stateOf(page), ["Summary", true]));
  await goBack(page);
  check("Back leads from the Summary tab to the inbox and leaves the mail open",
    same(await stateOf(page), ["Inbox", true]) && await inMail(page, () => document.isTheSame));
  await goBack(page);
  await mailIsGone(page);
  check("the next Back closes the mail", same(await stateOf(page), ["Inbox", false]));
  await hasNothingToClose(page);
}

// Comes before the window changes its size, which moves a mail on purpose.
async function nothingJumped({ page }) {
  const shifts = await page.evaluate(() => new Promise((done) => {
    const observer = new PerformanceObserver((list) => done(list.getEntries().length));
    observer.observe({ type: "layout-shift", buffered: true });
    setTimeout(() => done(0), 500);
  }));
  check("nothing in the page jumped so far", shifts === 0, shifts);
}

// The next Back would leave the app, as it should.
async function hasNothingToClose(page) {
  await until("the history to settle", () => page.evaluate(() => history.state === null));
  check("after that there is nothing left to go back to in the app", true);
}

async function backInTheNarrowWindow({ page }, shoot) {
  await resize(page, 600, 900);
  const list = await stillPicture(page);
  await openThread(page, "Newsletter");
  check("in a narrow window a mail covers the list and the tabs",
    same((await layer(page)).edges, [0, 88, 600, 900]));
  await goBack(page);
  await mailIsGone(page);
  // The line of the mail is not bold any more, the ones above it are as before.
  const above = [0, 0, 600, rowOf("Newsletter").top];
  check("Back closes it and shows the list again",
    await eyes.differences(list, await stillPicture(page), above) === 0);
  await selectTab(page, "Summary");
  check("the tabs change in a narrow window too", same(await stateOf(page), ["Summary", false]));
  await goBack(page);
  check("Back leads to the inbox", same(await stateOf(page), ["Inbox", false]));
  await hasNothingToClose(page);

  // As after a wide window was made narrow.
  await resize(page, 1000, 900);
  await openThread(page, "Newsletter");
  await selectTab(page, "Summary");
  await resize(page, 600, 900);
  await shoot(page, "narrow");
  await goBack(page);
  await mailIsGone(page);
  check("Back closes what is on top first", same(await stateOf(page), ["Summary", false]));
  await goBack(page);
  check("and then changes the tab", same(await stateOf(page), ["Inbox", false]));
  await hasNothingToClose(page);
  await resize(page, 1000, 900);
}

// ---------------------------------------------------------- the Summary tab

async function noModel({ page, strangers, complaints }, shoot) {
  await selectTab(page, "Summary");
  const picture = await stillPicture(page);
  await shoot(page, "summary-no-model");
  const { card } = cardOf(page);
  const [left, top, right, bottom] = card;
  const { colours, areas: [title, hint, model, size, action, rest] } = await eyes.look(
    picture, [[left + 30, top + 4], [left + 30, top - 4]], [
      [16, 16, 200, 48], [16, 64, 340, 80], [left + 14, top + 14, left + 180, top + 34],
      [left + 14, top + 34, left + 80, top + 50], [right - 70, top + 20, right - 14, top + 44],
      [0, bottom + 1, columnOf(page), listEnd(page)],
    ],
  );
  check("without a model the Summary tab shows its title and what to do",
    title.brightest === WHITE && hint.text > 0.03, { title, hint });
  check("and the card of the model, with its name, its size and how to get it",
    same(colours.map(String), [ZINC_900, "0,0,0"]) && model.brightest === WHITE
    && size.text > 0.03 && action.text > 0.03, { colours, model, size, action });
  check("below it is nothing", rest.text === 0, rest);
  check("so far the app has asked no other server for anything", strangers.length === 0, strangers);

  // Chrome cannot find the server of the model in this check.
  await page.mouse.click((left + right) / 2, (top + bottom) / 2);
  const error = [[16, bottom + 8, 200, bottom + 28], [16, bottom + 32, right, bottom + 72]];
  const failed = await until("the end of the download", async () => {
    const { areas } = await eyes.look(await page.screenshot(), [], error);
    return same(areas.map(({ brightest }) => brightest), [RED_400, ZINC_400]);
  }).catch(() => false);
  await shoot(page, "summary-no-network");
  check("without a network a tap on the card tells in red that it failed, and why", failed);
  check("the card is as before then, to be tapped again",
    await eyes.differences(picture, await stillPicture(page), card) === 0);
  check("it asked for the file of the model, and only once",
    strangers.length === 1 && strangers[0].endsWith(".gguf"), strangers);
  // Chrome itself and web/model-store.js.
  const noise = complaints.splice(0).filter((it) => !/ERR_NAME_NOT_RESOLVED|broke off/.test(it));
  check("nothing else complained", noise.length === 0, noise);
  await selectTab(page, "Inbox");
}

// ------------------------------------------------------------- the keyboard

async function keysInAMail({ page }) {
  const focused = () => page.evaluate(() => document.activeElement.tagName);
  const press = async (key) => {
    await page.keyboard.press(key);
    // From one process of Chrome to the other and back.
    for (let i = 0; i < 3; i += 1) await twoFrames(page);
  };
  const walkIn = () => until("Tab to reach the mail", async () => {
    await press("Tab");
    return await focused() === "IFRAME";
  });
  // Returns the links on the way.
  const walkOut = async (key) => {
    const links = [];
    while (links.length < 9) {
      await press(key);
      if (await focused() !== "IFRAME") break;
      links.push(await inMail(page, () => document.activeElement.shadowRoot?.activeElement?.href));
    }
    return links;
  };

  await openThread(page, "Newsletter");
  // So low that the mail is longer than its place.
  await resize(page, 1000, 420);
  await walkIn();
  const scrolled = () => inMail(page, () => document.scrollingElement.scrollTop);
  for (const key of ["ArrowDown", "PageDown", "Home", "Space", "End"]) {
    const before = await scrolled();
    await until(`${key} to scroll the mail`, async () => {
      // A press gets lost while the mail still glides from the one before.
      await page.keyboard.press(key);
      await pause(300);
      const now = await scrolled();
      return key === "Home" ? now === 0 : now > before;
    });
  }
  check("the arrows, Page Down, Space, Home and End scroll a mail that has the keys", true);

  const links = await walkOut("Tab");
  check("Tab leads through its links and then back to egui",
    same(links.map((it) => it?.slice(0, 13)), ["https://examp", "mailto:ogrod@"])
    && await focused() === "CANVAS", { links, focused: await focused() });
  await page.keyboard.press("Escape");
  await mailIsGone(page);
  check("where the next key is heard", true);
  await resize(page, 1000, 900);
  await toTheTop(page);

  await openThread(page, "Newsletter");
  await walkIn();
  const [left, top, right] = mailAreaOf(page);
  const { areas: [mark] } = await eyes.look(
    await page.screenshot(), [], [[left + 9, top - 2, right - 9, top]],
  );
  check("a line above the mail tells that it has the keys", mark.brightest === ACCENT, mark);
  const back = await walkOut("Shift+Tab");
  check("Shift+Tab leads through them from the last one on, and out as well",
    same(back, links.toReversed()) && await focused() === "CANVAS",
    { back, focused: await focused() });
  await page.keyboard.press("Escape");
  await mailIsGone(page);
  check("where the next key is heard, too", true);

  // A small window has nothing beside the mail: what scrolls is meant for it.
  await resize(page, 600, 420);
  await openThread(page, "Meeting", async () => {
    for (const key of ["Home", "ArrowDown", "ArrowDown"]) await press(key);
    await until("the ring around the third mail", () => hasRing(page, rowOf("Meeting")));
    await press("Enter");
  });
  await until("Page Down to lead into the mail and through it", async () => {
    await press("PageDown");
    return await focused() === "IFRAME" && await scrolled() > 0;
  });
  await walkOut("Tab");
  check("a mail opened with Enter is read with Page Down and left with Tab",
    await focused() === "CANVAS", await focused());
  await press("Escape");
  await mailIsGone(page);
  check("after Escape the ring is around its line again", await until("the ring",
    () => hasRing(page, rowOf("Meeting")), 5000).catch(() => false));
  await resize(page, 1000, 900);
  await toTheTop(page);
}

async function hasRing(page, { top, bottom }) {
  const { areas: [edge] } = await eyes.look(
    await page.screenshot(), [], [[0, top + 12, 8, bottom - 12]],
  );
  return edge.brightest === ACCENT;
}

// The list follows the keyboard, and the rows are where they stand at first.
async function toTheTop(page) {
  await page.mouse.move(180, 250);
  await page.mouse.wheel(0, -3000);
  await stillPicture(page);
}
