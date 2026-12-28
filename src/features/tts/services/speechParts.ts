import type { VoiceModel } from './voices';

type VoiceKind = VoiceModel['kind'];

/** A shorter part sounds clipped alone, so it is read with the next one. */
const MIN_LENGTH = 25;
/** A longer part is hard for the voices, so it is cut even between words. */
const MAX_LENGTH = 180;
/** Seconds to wait for the first part, once the voice is loaded. */
const MAX_FIRST_WORK = 3.5;

/** Seconds of work for a part, measured on a Pixel 9a. */
const WORK: Record<VoiceKind, { perPart: number; perLetter: number }> = {
  piper: { perPart: 0.1, perLetter: 0.007 },
  supertonic: { perPart: 0.5, perLetter: 0.039 },
};

const SENTENCE_END = /(?<=[.!?…]["”’)]*)\s+(?=["„“(]?[\p{Lu}\d])/u;
const PAUSE = /(?<=[,;:])\s/g;
/**
 * Before these words a reader may take a breath, but not inside a range such
 * as "from Saturday to Sunday", which would then mean something else.
 */
const BREATH =
  /(?<!\s(?:z|ze)\s\S+)(?<!\s(?:od|from|between|między)\s(?:\S+\s){0,4}\S+)\s(?=(?:i|oraz|lub|albo|ale|że|bo|aby|żeby|gdy|na|do|w|we|z|ze|od|dla|po|przez|przed|and|or|but|that|which|because|to|for|with|in|on|from|by|at)\s)/gi;
const SPACE = /\s/g;

/** Places to cut that leave both sides long enough to sound right. */
const findCuts = (sentence: string, place: RegExp): number[] =>
  [...sentence.matchAll(place)]
    .map(({ index }) => index)
    .filter(
      (cut) =>
        cut >= MIN_LENGTH &&
        cut <= MAX_LENGTH &&
        sentence.length - cut > MIN_LENGTH,
    );

/** A comma sounds better than a breath, so it may come this much later. */
const COMMA_TOLERANCE = 1.4;

/** The best place within the limit, or else the nearest one after it. */
function findCut(sentence: string, limit: number): number | undefined {
  const pauses = findCuts(sentence, PAUSE);
  const breaths = findCuts(sentence, BREATH);
  const cut =
    pauses.findLast((pause) => pause <= limit) ??
    pauses.find((pause) => pause <= limit * COMMA_TOLERANCE) ??
    breaths.findLast((breath) => breath <= limit) ??
    [...pauses, ...breaths].sort((a, b) => a - b)[0];
  if (cut !== undefined || sentence.length <= MAX_LENGTH) return cut;
  return findCuts(sentence, SPACE).pop();
}

/** Seconds of sound in a part, with the pause after it. */
const estimateSound = ({ length }: string): number => 0.4 + 0.065 * length;

/** How long the next part may be to be ready when the ones before were heard. */
function getLimit(parts: string[], kind: VoiceKind): number {
  const { perPart, perLetter } = WORK[kind];
  const sound = parts.reduce((sum, part) => sum + estimateSound(part), 0);
  const work = parts
    .slice(1)
    .reduce((sum, { length }) => sum + perPart + perLetter * length, 0);
  const time = parts.length ? sound - work : MAX_FIRST_WORK;
  return Math.min(MAX_LENGTH, (time - perPart) / perLetter);
}

/** Without a mark the voice would read the part like the end of a sentence. */
const closePart = (part: string): string =>
  /[\p{L}\p{N}]$/u.test(part) ? `${part},` : part;

/**
 * Divides a text into parts to make one after another, so that the first one
 * can be heard while the others are being made. A sentence is divided only if
 * silence would follow otherwise, at a place where a reader could pause.
 */
export function splitSpeech(text: string, kind: VoiceKind): string[] {
  const parts: string[] = [];
  let rest = '';

  for (const sentence of text.split(SENTENCE_END)) {
    rest = rest ? `${rest} ${sentence}` : sentence;
    if (rest.length < MIN_LENGTH) continue;
    while (rest.length > getLimit(parts, kind)) {
      const cut = findCut(rest, getLimit(parts, kind));
      if (cut === undefined) break;
      parts.push(closePart(rest.slice(0, cut)));
      rest = rest.slice(cut).trim();
    }
    parts.push(rest);
    rest = '';
  }
  if (rest) parts.push(rest);
  return parts;
}

/** Seconds of silence after a part, as a reader would make it. */
export function getPauseAfter(part: string, isLast: boolean): number {
  if (isLast) return 1;
  return /[.!?…]["”’)]*$/.test(part) ? 0.35 : 0.1;
}
