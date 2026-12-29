// What summary-smoke.mjs measures: what the engine does behind the screens, and
// the memory of the browser.

import { execFile } from "node:child_process";
import fs from "node:fs";
import path from "node:path";
import { setTimeout as pause } from "node:timers/promises";
import { promisify } from "node:util";

const run = async (...command) =>
  (await promisify(execFile)(...command, { maxBuffer: 1 << 28 })).stdout;

// Copies the app and lets the copy tell what its engine does. With an address it
// takes the file of the model from there: the real one is compiled in.
export function copyThatTells(site, folder, address) {
  fs.cpSync(site, folder, { recursive: true });
  const [build] = fs.readdirSync(folder).filter((name) => !name.includes("."));
  const bridge = path.join(folder, build, "model.js");
  let code = fs.readFileSync(bridge, "utf8");
  const replace = (from, to) => {
    if (code.split(from).length !== 2) throw new Error(`model.js has no ${from}`);
    code = code.replace(from, () => to);
  };
  // Keeps the name for everyone else and notes what comes out.
  const tell = (head, name, parameters, list, note) => replace(`${head}function ${name}(${parameters}) {`,
    `${head}function ${name}(${parameters}) {
  const from = performance.now();
  const result = await ${name}Itself(${parameters});
  window.${list}.push({ ms: performance.now() - from, ${note} });
  return result;
}
async function ${name}Itself(${parameters}) {`);
  code = `window.answers = [];\nwindow.starts = [];\n${code}`;
  tell("export async ", "write", "file, prompt, sampling", "answers", "seed: sampling.seed, ...result");
  tell("async ", "start", "file, isOnGpu", "starts", "isOnGpu");
  if (address) {
    replace("store.postMessage({ task, file });",
      `store.postMessage({ task, file: { ...file, url: ${JSON.stringify(address)} } });`);
  }
  fs.writeFileSync(bridge, code);
}

export const notesOf = (page) => page.evaluate(() => ({
  answers: window.answers, starts: window.starts,
}));

// Asks macOS what it counts for processes: the footprint of the activity monitor,
// with what lies on the GPU. `top` tells the same, but on a busy machine it needs
// longer than all summaries together.
const FOOTPRINT = `
import ctypes, sys
library = ctypes.CDLL("/usr/lib/libproc.dylib")
for pid in map(int, sys.argv[1:]):
    usage = (ctypes.c_uint64 * 64)()
    if library.proc_pid_rusage(pid, 4, usage) == 0:
        print(pid, usage[9] >> 20)
`;

// The megabytes of the tab and of the GPU process of the browser with this profile.
export async function memoryOf(profile) {
  const most = { renderer: 0, "gpu-process": 0 };
  if (process.platform !== "darwin") return most;
  const all = await run("ps", ["-Ao", "pid,command"]);
  const types = new Map(all.split("\n").filter((line) => line.includes(profile)).flatMap((line) => {
    const [, pid, type] = /^\s*(\d+) .*--type=(renderer|gpu-process)/.exec(line) ?? [];
    return pid ? [[pid, type]] : [];
  }));
  const table = await run("python3", ["-c", FOOTPRINT, ...types.keys()]);
  for (const [, pid, megabytes] of table.matchAll(/^(\d+) (\d+)$/gm)) {
    // The tab is the largest renderer, beside the frame of a mail and a spare one.
    const type = types.get(pid);
    most[type] = Math.max(most[type], Number(megabytes));
  }
  return most;
}

// Looks again and again. The function it returns stops that and tells the most.
export function watchMemory(profile) {
  const most = { renderer: 0, "gpu-process": 0 };
  let isOver = false;
  const watching = (async () => {
    while (!isOver) {
      const now = await memoryOf(profile);
      for (const type of Object.keys(most)) most[type] = Math.max(most[type], now[type]);
      await pause(200);
    }
    return most;
  })();
  return () => {
    isOver = true;
    return watching;
  };
}

export const middle = (numbers) => numbers.toSorted((a, b) => a - b)[Math.floor(numbers.length / 2)];
