import { francAll } from 'franc-min';
import type { SpeechLanguage } from './voices';

export const DEFAULT_LANG: SpeechLanguage = 'en';

/** Shorter texts say too little about their language. */
const MIN_LENGTH = 20;

/** Letters that Polish has and English does not. */
const POLISH_LETTERS = /[ąćęłńóśźż]/gi;

/** One such letter in this many is a Polish text, fewer may be just a name. */
const LETTERS_PER_POLISH_LETTER = 40;

/**
 * Chooses between the languages the voices speak. Comparing only these two
 * keeps a Polish text from being taken for Czech or Croatian, and then read
 * by an English voice.
 */
export function detectLang(text: string): SpeechLanguage {
  const polishLetters = text.match(POLISH_LETTERS)?.length ?? 0;
  if (polishLetters * LETTERS_PER_POLISH_LETTER >= Math.max(text.length, 1)) {
    return 'pl';
  }

  const [best] = francAll(text, {
    only: ['pol', 'eng'],
    minLength: MIN_LENGTH,
  });
  return best?.[0] === 'pol' ? 'pl' : DEFAULT_LANG;
}
