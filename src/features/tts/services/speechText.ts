import { Verbalizer } from 'verbalis/core';
import { language as english } from 'verbalis/en';
import { language as polish } from 'verbalis/pl';
import type { SpeechLanguage } from './voices';

const WORDS: Record<SpeechLanguage, { linkTo: string; until: string }> = {
  pl: { linkTo: 'link do', until: 'do' },
  en: { linkTo: 'link to', until: 'to' },
};

const VERBALIZERS: Record<SpeechLanguage, () => Verbalizer> = {
  pl: () => new Verbalizer(polish()),
  en: () => new Verbalizer(english()),
};
const verbalizers: Partial<Record<SpeechLanguage, Verbalizer>> = {};

function getVerbalizer(lang: SpeechLanguage): Verbalizer {
  return (verbalizers[lang] ??= VERBALIZERS[lang]());
}

const ENTITIES: Record<string, string> = {
  '&nbsp;': ' ',
  '&amp;': '&',
  '&lt;': '<',
  '&gt;': '>',
  '&quot;': '"',
  '&#39;': "'",
};

/** Emoji, arrows and other pictures, with the characters that join them. */
const PICTURES =
  /[\u{1F000}-\u{1FAFF}\u{2190}-\u{21FF}\u{2300}-\u{23FF}\u{2460}-\u{27BF}\u{2B00}-\u{2BFF}\u{FE00}-\u{FE0F}\u{200B}-\u{200D}\u{20E3}\u{E0020}-\u{E007F}]/gu;

/** What the voices cannot say. They would skip it or make a noise. */
const UNREADABLE = /[^\p{Script=Latin}\p{M}\d\s.,!?;:'"()%&/+…„”“’‘–—-]/gu;

function removeMarkup(text: string): string {
  return text
    .replace(/&(?:nbsp|amp|lt|gt|quot|#39);/g, (entity) => ENTITIES[entity]!)
    .replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/<\/?[a-z][a-z\d]*(?:\s[^<>]*)?\/?>/gi, ' ')
    .replace(/^\s*(?:#{1,6}|>|[-*•–]|\d+[.)])\s+/gm, '')
    .replace(/```\w*|`/g, '')
    .replace(/(\*\*|__|~~)(.+?)\1/g, '$2')
    .replace(/(^|\W)[*_](\S(?:.*?\S)?)[*_](?=\W|$)/gm, '$1$2')
    .replace(PICTURES, ' ');
}

/** A full address read letter by letter helps nobody, its site is enough. */
function shortenLinks(text: string, lang: SpeechLanguage): string {
  return text.replace(
    /<?\bhttps?:\/\/(?:www\.)?([^\s/?#<>:]+)(?::\d+)?[^\s<>]*?(?=[.,;:!?)]*(?:\s|>|$))>?/gi,
    (_, site: string) => `${WORDS[lang].linkTo} ${site}`,
  );
}

const endLines = (text: string): string =>
  text
    .split(/\n+/)
    .map((line) => line.trim())
    .filter(Boolean)
    .map((line) => (/[.!?…:;,]["”’)]*$/.test(line) ? line : `${line}.`))
    .join(' ');

/** Writes a text the way it is read aloud, without marks meant for the eye. */
export function toSpeechText(text: string, lang: SpeechLanguage): string {
  const plain = shortenLinks(removeMarkup(text), lang).replace(
    /(\d{1,2}[:.]\d{2})\s*[-–—]\s*(\d{1,2}[:.]\d{2})(?!\d)/g,
    `$1 ${WORDS[lang].until} $2`,
  );
  const spoken = getVerbalizer(lang)
    .process(endLines(plain))
    .replace(UNREADABLE, ' ')
    .replace(/\s+([.,!?;:])/g, '$1')
    .replace(/\s+/g, ' ')
    .trim();
  return /[\p{L}\d]/u.test(spoken) ? spoken : '';
}
