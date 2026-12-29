// Records what the TypeScript app answers, so that the Rust port can be
// compared with it. Run it from the root of the repository:
//
//   bun rust/golden/record.mjs
//
// It needs no node_modules. SCHEMA.md describes the files it writes.
import { mkdir } from 'node:fs/promises';
import { dirname, join } from 'node:path';
import { DEMO_ZONE, recordDemo } from './recorder/demo.mjs';
import { formatDemoMailbox, formatRecording } from './recorder/format.mjs';
import { recordZone, ZONES } from './recorder/recorder.mjs';

const GOLDEN = import.meta.dir;

// Bun reads TZ once, so every time zone gets a process of its own.
const zone = process.argv[2];
if (zone) {
  const parts = await recordZone(zone);
  if (zone === DEMO_ZONE) parts.push(...(await recordDemo()));
  await Bun.write(Bun.stdout, JSON.stringify(parts));
} else {
  const recordings = await Promise.all(ZONES.map(recordInProcess));
  for (const [file, text] of toFiles(recordings.flat())) {
    const path = join(GOLDEN, file);
    await mkdir(dirname(path), { recursive: true });
    await Bun.write(path, text);
    console.log(`${file}: ${text.length} characters`);
  }
}

async function recordInProcess(name) {
  const child = Bun.spawn([process.execPath, import.meta.path, name], {
    env: { ...process.env, TZ: name },
    stderr: 'inherit',
  });
  const output = await new Response(child.stdout).text();
  if ((await child.exited) !== 0) throw new Error(`Recording ${name} failed`);
  return JSON.parse(output);
}

/** Puts together what the processes recorded of the same function. */
function toFiles(parts) {
  const files = new Map();
  for (const part of parts) {
    if (part.mailbox) {
      files.set(part.file, part);
      continue;
    }
    const file = files.get(part.file) ?? { source: part.source, functions: {} };
    (file.functions[part.name] ??= []).push(...part.cases);
    files.set(part.file, file);
  }
  return [...files].map(([name, file]) => [
    name,
    file.mailbox ? formatDemoMailbox(file.mailbox) : formatRecording(file),
  ]);
}
