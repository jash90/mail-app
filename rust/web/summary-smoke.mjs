// Uses the model of the app the way a person would, in the installed Google
// Chrome: downloads it in the Summary tab, cancels, goes on, reads the
// summaries, and all of it once more without a network. Tells how long that
// takes and how much memory:
//   web/build.sh
//   node web/summary-smoke.mjs --model folder/Qwen3.5-2B-Q4_K_M.gguf
//     The file of DEFAULT_MODEL in mail_app_core::models, from this disk.
//   node web/summary-smoke.mjs --huggingface
//     The same from its real address, which takes as long as 1.28 GB take.
// --no-gpu: with threads only. --shots folder: pictures of the screens, wide and
// phone-sized. --site folder: another build than the one of build.sh.

import fs from "node:fs";
import os from "node:os";
import path from "node:path";
import { parseArgs } from "node:util";
import { serveModel, stored } from "./model-tools.mjs";
import {
  cardOf, closeButtonOf, columnOf, DESKTOP, LINE, middleOf, PHONE, rowOf, stillPicture, tabOf,
  visit,
} from "./screens.mjs";
import {
  builtSite, check, finish, firstFrame, launch, launchWith, mailIsGone, mailIsThere, openEyes,
  pause, serve, twoFrames, until,
} from "./smoke-tools.mjs";
import { copyThatTells, memoryOf, middle, notesOf, watchMemory } from "./summary-tools.mjs";

const { values: options } = parseArgs({
  options: {
    model: { type: "string" },
    huggingface: { type: "boolean", default: false },
    "no-gpu": { type: "boolean", default: false },
    shots: { type: "string" },
    site: { type: "string", default: builtSite },
  },
});
if (!options.model === !options.huggingface) {
  throw new Error("summary-smoke.mjs --model file or --huggingface");
}

const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const [WHITE, ZINC_300, ZINC_900] = ["255,255,255", "212,212,216", "24,24,27"];
const BLUE_500 = "43,127,255";

// The unread mails of the demo mailbox. Who has opened the newsletter has one less.
const UNREAD = 9;
// The seed of the model and the number of the first job.
const FIRST_SEED = 11 + 1;
// Milliseconds for a summary on a busy machine without a GPU, and for the download.
const [PATIENCE, HOURS] = [180_000, 4 * 3_600_000];

let eyes;
let profile;
let address;
// The Summary tab before the model was there.
let empty;

async function open(screen) {
  const context = await launchWith(profile, { ...screen, locale: "en-US" });
  if (options["no-gpu"]) {
    await context.addInitScript(() => { delete Navigator.prototype.gpu; });
  }
  const page = await context.newPage();
  const complaints = await visit(page, address);
  const press = async (at) => {
    await (screen.hasTouch ? page.touchscreen.tap(...at) : page.mouse.click(...at));
    await twoFrames(page);
  };
  return { context, page, complaints, press };
}

async function shoot(page, name) {
  if (options.shots) await page.screenshot({ path: path.join(options.shots, `app-web-${name}.png`) });
}

async function openNewsletter({ page, press }) {
  // This mailbox does not begin with the two samples.
  const [x, y] = middleOf(rowOf("Newsletter"));
  await press([x, y - 2 * LINE]);
  await mailIsThere(page);
}

// -------------------------------------------------------------- the download

// How much of the bar is blue. Undefined when there is none.
async function progressOf(page) {
  const [left, top, right, bottom] = cardOf(page).progress;
  const points = Array.from({ length: right - left }, (_, i) => [left + i, (top + bottom) / 2]);
  const { colours } = await eyes.look(await page.screenshot(), points);
  const blue = colours.filter(([, , b]) => b > 200).length;
  const grey = colours.filter(([r, , b]) => r > 50 && b < 80).length;
  return blue + grey > points.length - 6 ? blue / points.length : undefined;
}

async function theDownload({ page, press }) {
  await press(tabOf(page, "Summary"));
  const { card, cancel } = cardOf(page);
  const middleOfCard = [(card[0] + card[2]) / 2, (card[1] + card[3]) / 2];
  empty = await stillPicture(page);
  await press(middleOfCard);
  const seen = [];
  await until("a third of the model", async () => {
    const progress = await progressOf(page);
    if (progress !== undefined) seen.push(progress);
    return progress > 0.33;
  }, HOURS);
  await shoot(page, "summary-loading");
  check("a tap on the card starts the download, and a bar shows how far it is",
    seen.length > 3 && seen.every((it, i) => i === 0 || it >= seen[i - 1]), seen);
  await press(cancel);
  await until("the card to be as before", async () =>
    await eyes.differences(empty, await page.screenshot(), card) === 0);
  check("Anuluj stops it, and the card can be tapped again", true);
  const kept = Object.values(await stored(page));
  check("what is there is kept", kept.length === 1 && kept[0] > 100_000_000, kept);
  await press(middleOfCard);
  const start = Date.now();
  const again = await until("the bar", () => progressOf(page));
  check("the next tap goes on from there", again >= seen.at(-1) - 0.02, [seen.at(-1), again]);
  await until("the whole model", async () => (await notesOf(page)).starts.length > 0, HOURS);
  console.log(`        the rest of it took ${Math.round((Date.now() - start) / 1000)} s, with its hash`);
}

// ------------------------------------------------------------- the summaries

// Waits for all of them, since the tab was opened or the model has come.
async function theSummaries({ page }, when, unread, firstSeed = FIRST_SEED) {
  const start = Date.now();
  const stopWatching = watchMemory(profile);
  // Below the title and the banner stand the sender, two lines of subject and this.
  const firstText = [32, 216, columnOf(page) - 32, 236];
  let msToFirst;
  let isFirstThere = false;
  await until(`the summaries ${when}`, async () => {
    const { answers } = await notesOf(page);
    if (answers.length > 0) msToFirst ??= Date.now() - start;
    if (answers.length > 0 && answers.length < unread && !isFirstThere) {
      const { areas: [text] } = await eyes.look(await page.screenshot(), [], [firstText]);
      isFirstThere = text.brightest === ZINC_300;
    }
    return answers.length === unread;
  }, unread * PATIENCE);
  const memory = await stopWatching();
  const { answers, starts } = await notesOf(page);
  check(`${when}: the first card has its summary while the others wait for theirs`, isFirstThere);
  check(`${when}: all unread mails get a whole one`,
    answers.every(({ text, isFinished }) => text?.trim().length > 20 && isFinished), answers);
  check(`${when}: every one is written with another seed`,
    same(answers.map(({ seed }) => seed), answers.map((_, i) => firstSeed + i)), answers);
  await until("the model to leave the memory", async () => page.workers().length === 0);
  check(`${when}: the model leaves the memory afterwards`, true);

  tell({ answers, starts, memory, msToFirst });
  return answers;
}

function tell({ answers, starts, memory, msToFirst }) {
  const usual = (value) => Math.round(middle(answers.map(value)));
  // Of llama.cpp: reading the prompt, then writing.
  const toFirstText = usual(({ timings: { prompt_ms: reading, predicted_ms: writing, predicted_n: tokens } }) =>
    reading + writing / tokens);
  const speed = usual(({ text, timings }) => [...text].length * 1000 / timings.predicted_ms);
  for (const line of [
    ...starts.map(({ ms, isOnGpu }) =>
      `loaded in ${Math.round(ms)} ms ${isOnGpu ? "with WebGPU" : "with threads only"}`),
    `first summary on the screen after ${msToFirst} ms`,
    `the usual one: first text after ${toFirstText} ms, then ${speed} characters a second, `
      + `ready after ${usual(({ ms }) => ms)} ms`,
    `at most ${memory.renderer} MB in the tab and ${memory["gpu-process"]} MB in the GPU process`,
    `load average ${Math.round(os.loadavg()[0])}`,
  ]) console.log(`        ${line}`);
}

async function theCards({ page }) {
  const picture = await stillPicture(page);
  const right = columnOf(page) - 32;
  // The banner is gone, so the first card stands right below the title.
  const { colours, areas: [subject, text] } = await eyes.look(
    picture, [[24, 80], [24, 60]], [[32, 104, right, 152], [32, 160, right, 180]],
  );
  check("at the end the cards stand below the title, each with a subject and a summary",
    same(colours.map(String), [ZINC_900, "0,0,0"]) && subject.brightest === WHITE
    && text.brightest === ZINC_300, { colours, subject, text });
}

// The card of a model that is there has a blue border and stands below the last
// summary.
async function holdCard({ page }) {
  await page.mouse.move(180, 400);
  await page.mouse.wheel(0, 10_000);
  const heights = Array.from({ length: page.viewportSize().height }, (_, y) => y);
  const { colours } = await eyes.look(await stillPicture(page), heights.map((y) => [17, y]));
  const border = heights.filter((_, i) => String(colours[i]) === BLUE_500);
  await page.mouse.move(180, middle(border));
  await page.mouse.down();
  await pause(800);
  await page.mouse.up();
}

// Asks for the deletion and says yes. The button for that is the only red thing.
async function deleteModel(app) {
  const { page, press } = app;
  await holdCard(app);
  const { red: [left, top, right, bottom] } = await eyes.look(await stillPicture(page));
  check("holding the card asks first", right - left > 100 && bottom - top === 44,
    [left, top, right, bottom]);
  await press([(left + right) / 2, (top + bottom) / 2]);
}

// As before the download.
const isEmpty = async (page) =>
  await eyes.differences(empty, await stillPicture(page), cardOf(page).card) === 0;
const becomesEmpty = (page) => until("the card", () => isEmpty(page)).catch(() => false);

async function theDeletion(app) {
  const { page } = app;
  await deleteModel(app);
  await until("the model to be deleted", async () => same(await stored(page), {}));
  check("Usuń deletes it, and the tab is as it was before the download", await becomesEmpty(page));
}

// Another tab deletes the model or reads it, without a word to this one.
async function anotherTab(app) {
  const { page, press, context, complaints } = app;
  const whole = await stored(page);
  await page.reload();
  await firstFrame(page);
  // It has seen its model by then.
  await pause(2000);
  await page.evaluate(async () => {
    const folder = await (await navigator.storage.getDirectory()).getDirectoryHandle("cache");
    for await (const name of folder.keys()) if (name.endsWith(".sha256")) await folder.removeEntry(name);
  });
  await press(tabOf(page, "Summary"));
  check("a model that has gone is offered for download again, in place of errors",
    await becomesEmpty(page) && (await notesOf(page)).answers.length === 0);
  const [left, top, right, bottom] = cardOf(page).card;
  await press([(left + right) / 2, (top + bottom) / 2]);
  // Without a network: only its mark was missing.
  await theSummaries(app, "with the file found again", UNREAD, FIRST_SEED + 1);

  const other = await context.newPage();
  await other.goto(address);
  await other.evaluate(() => new Promise((isOpen) => {
    const read = async () => {
      const folder = await (await navigator.storage.getDirectory()).getDirectoryHandle("cache");
      for await (const file of folder.values()) {
        if (file.name.endsWith(".gguf")) {
          self.kept = await file.createSyncAccessHandle({ mode: "read-only" });
        }
      }
      postMessage("open");
    };
    window.reader = new Worker(URL.createObjectURL(new Blob([`(${read})()`])));
    window.reader.onmessage = isOpen;
  }));
  await page.bringToFront();
  await deleteModel(app);
  await until("the refusal", async () => complaints.some((it) => it.includes("was not deleted")));
  complaints.length = 0;
  await stillPicture(page);
  check("a model that cannot be deleted stays, with its summaries",
    same(await stored(page), whole) && !(await isEmpty(page)));
  await other.close();
}

// The three screens, by the way in a new browser without a network.
async function takePictures(name, screen) {
  const app = await open(screen);
  const { page, press } = app;
  await stillPicture(page);
  await shoot(page, `${name}list`);
  await openNewsletter(app);
  await stillPicture(page);
  await shoot(page, `${name}thread`);
  await press(closeButtonOf(page));
  await mailIsGone(page);
  await press(tabOf(page, "Summary"));
  await until("the summaries", async () =>
    (await notesOf(page)).answers.length === UNREAD - 1, UNREAD * PATIENCE);
  await until("the model to leave the memory", async () => page.workers().length === 0);
  await stillPicture(page);
  await shoot(page, `${name}summary`);
  await app.context.close();
}

// ---------------------------------------------------------------------------

// Holds the profile of the browser with the model in it.
const temporary = fs.mkdtempSync(path.join(os.tmpdir(), "mail-summary-"));
let problem;
try {
  eyes = await openEyes(await launch(1, true));
  const source = options.huggingface ? undefined : await serveModel(options.model);
  // Slow enough to see something of it.
  source?.faults.push({ pace: 1 << 20 });
  const site = path.join(temporary, "site");
  copyThatTells(options.site, site, source?.url);
  profile = path.join(temporary, "profile");
  const server = await serve(site);
  address = server.address;

  let app = await open(DESKTOP);
  const { complaints } = app;
  await openNewsletter(app);
  check("the newsletter opens beside the list", true);
  await app.press(closeButtonOf(app.page));
  await mailIsGone(app.page);
  const { renderer: tab, "gpu-process": gpu } = await memoryOf(profile);
  console.log(`        without the model: ${tab} MB in the tab, ${gpu} MB in the GPU process`);
  await theDownload(app);
  const answers = await theSummaries(app, "after the download", UNREAD - 1);
  for (const { text } of answers) console.log(`        - ${text.replaceAll("\n", " / ")}`);
  await theCards(app);

  await server.stop();
  source?.close();
  await app.page.reload();
  await firstFrame(app.page);
  await app.press(tabOf(app.page, "Summary"));
  await theSummaries(app, "without a network", UNREAD);
  if (options.shots) {
    await app.context.close();
    await takePictures("", { viewport: { width: 1100, height: 760 }, deviceScaleFactor: 2 });
    await takePictures("phone-", { ...PHONE, viewport: { width: 393, height: 852 } });
    app = await open(DESKTOP);
    await app.press(tabOf(app.page, "Summary"));
    await theSummaries(app, "in a new browser", UNREAD);
  }
  check("nothing complained in the console", complaints.length === 0, complaints);
  await anotherTab(app);
  await theDeletion(app);
} catch (error) {
  problem = error;
}
// Comes last, so it runs when the browsers are gone and write nothing more.
process.on("exit", () => fs.rmSync(temporary, { recursive: true, force: true }));
finish(problem);
