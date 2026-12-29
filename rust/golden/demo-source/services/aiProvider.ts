import type { AiProvider, ChatMessage } from '@/src/features/ai';
import { DEMO_THREADS, ME } from '../fixtures';
import type { DemoThreadFixture } from '../types';
import { normalizeForSearch } from './text';

const SUBJECT_PREFIX_RE = /^((re|fwd?|odp|pd)\s*:\s*)+/i;

const normalizeSubject = (subject: string) =>
  normalizeForSearch(subject.replace(SUBJECT_PREFIX_RE, '').trim());

function abortError(): Error {
  const error = new Error('Aborted');
  error.name = 'AbortError';
  return error;
}

function lastUserMessage(messages: ChatMessage[]): string {
  return [...messages].reverse().find((m) => m.role === 'user')?.content ?? '';
}

/** Fallback summary for mail that is not in the fixtures (e.g. a reply sent during the demo). */
function firstSentences(content: string): string {
  const flat = content.replace(/\s+/g, ' ').trim();
  const sentences = flat.match(/[^.!?]+[.!?]+/g) ?? [flat];
  return sentences
    .slice(0, 2)
    .map((s) => s.trim())
    .join(' ')
    .slice(0, 300);
}

function summarize(prompt: string, bySubject: Map<string, string>): string {
  const subject = prompt.match(/^Subject: (.*)$/m)?.[1] ?? '';
  const known = bySubject.get(normalizeSubject(subject));
  if (known) return known;
  const content = prompt.match(/^Content: ([\s\S]*)$/m)?.[1] ?? '';
  return firstSentences(content) || `Wiadomość: ${subject}`;
}

/** Score reranker candidates 0–10 by how many query words appear in each candidate line. */
function rerank(prompt: string): string {
  const query = prompt.match(/Search query: "(.*)"/)?.[1] ?? '';
  const terms = normalizeForSearch(query).split(/\s+/).filter(Boolean);
  const candidates = prompt.match(/^\d+\. Subject:.*$/gm) ?? [];
  const scores = candidates.map((line) => {
    if (terms.length === 0) return 5;
    const text = normalizeForSearch(line);
    const hits = terms.filter((t) => text.includes(t)).length;
    return Math.round(3 + (7 * hits) / terms.length);
  });
  return JSON.stringify(scores);
}

function compose(prompt: string): string {
  const topic =
    prompt.match(/Write an email about: ([\s\S]*)$/)?.[1]?.trim() ?? '';
  return [
    'Dzień dobry,',
    `piszę w sprawie: ${topic || 'naszej ostatniej rozmowy'}.`,
    'Czy moglibyśmy umówić się na krótką rozmowę w tym tygodniu? Najlepiej pasuje mi wtorek lub czwartek po południu.',
    'Z góry dziękuję za odpowiedź.',
    `Pozdrawiam,\n${ME.name}`,
  ].join('\n\n');
}

function reply(prompt: string): string {
  const hint = prompt
    .match(/User's draft\/instructions: ([\s\S]*)$/)?.[1]
    ?.trim();
  return [
    'Dzień dobry,',
    'dziękuję za wiadomość.',
    hint
      ? `${hint.charAt(0).toUpperCase()}${hint.slice(1).replace(/\.?$/, '.')}`
      : 'Potwierdzam — wszystko jest dla mnie jasne. Wrócę z odpowiedzią najpóźniej jutro.',
    `Pozdrawiam,\n${ME.name}`,
  ].join('\n\n');
}

/**
 * AI provider for demo mode: returns the fixtures' ready-made summaries and canned Polish
 * compose/reply text instantly, without calling any AI backend or loading a local model.
 */
export function createDemoAiProvider(
  threads: DemoThreadFixture[] = DEMO_THREADS,
): AiProvider {
  const bySubject = new Map(
    threads.map((t) => [normalizeSubject(t.subject), t.summary]),
  );

  return {
    name: 'cloud',
    async generate(messages, signal, operation) {
      if (signal?.aborted) throw abortError();
      const prompt = lastUserMessage(messages);

      if (operation === 'rerank' || prompt.includes('Search query:'))
        return rerank(prompt);
      if (operation === 'compose' || prompt.includes('Write an email about:'))
        return compose(prompt);
      if (operation === 'reply' || prompt.includes('Original message:'))
        return reply(prompt);
      return summarize(prompt, bySubject);
    },
  };
}
