import {
  getActiveProviderName,
  getProvider,
  releaseLocalProvider,
} from '@/src/features/ai';
import {
  getAskRecords,
  saveAskRecord,
} from '@/src/shared/db/repositories/askRecords';
import { chunk } from '@/src/shared/services/chunk';
import { AIProviderError } from '@/src/shared/services/errors';
import { delay } from '@/src/shared/services/rateLimiter';
import { acquireAI } from '@/src/shared/services/resourceLock';
import type { EmailThread } from '@/src/shared/types';
import type { AskVerdict } from '@/src/shared/types/asks';
import { parseAskAnswer } from './askParser';
import { ASK_VERSION, buildAskMessages, type AskSource } from './askPrompt';

/** Small models on the phone lose track of long lists. */
const BATCH_SIZE = { cloud: 10, local: 2 };
/** The AI service allows few requests at a time, and summaries use it too. */
const RETRY_DELAYS_MS = [5_000, 15_000, 30_000];
/** More refusals in a row than this point to the service, not to the mail. */
const MAX_REFUSED = 3;

interface CheckOptions {
  signal: AbortSignal;
  /** Some verdicts were saved. */
  onBatch: () => void;
  /** A request failed and will be sent again after a pause. */
  onProblem: (message: string) => void;
}

const isAboutContent = (error: unknown) =>
  error instanceof AIProviderError &&
  ['REJECTED', 'UNREADABLE_ANSWER', 'EMPTY_RESPONSE'].includes(error.code);

const toSource = (thread: EmailThread): AskSource => ({
  from: thread.participants
    .map(({ name, email }) => (name ? `${name} <${email}>` : email))
    .join(', '),
  subject: thread.subject,
  snippet: thread.snippet,
  sentAt: thread.last_message_at,
});

function save(thread: EmailThread, verdict: AskVerdict): void {
  // "Done" was about an older message; a mail the user added stays added
  const previous = getAskRecords([thread.id]).get(thread.id);
  saveAskRecord(thread.id, {
    verdict,
    lastMessageAt: thread.last_message_at,
    version: ASK_VERSION,
    ...(previous?.choice === 'added' && { choice: 'added' }),
  });
}

/** Returns the threads the AI left out of its answer. */
async function checkBatch(
  threads: EmailThread[],
  reader: string,
  signal: AbortSignal,
): Promise<EmailThread[]> {
  const sources = threads.map(toSource);
  const answer = await getProvider().generate(
    buildAskMessages(sources, reader),
    signal,
    'asks',
  );
  const verdicts = parseAskAnswer(answer, sources);
  if (verdicts.every((verdict) => !verdict)) {
    throw new AIProviderError(
      'UNREADABLE_ANSWER',
      'The answer of the AI could not be read',
    );
  }

  return threads.filter((thread, index) => {
    const verdict = verdicts[index];
    if (verdict) save(thread, verdict);
    return !verdict;
  });
}

/**
 * Let the AI read the threads, one request at a time because of its rate
 * limit. What is saved before an error stays.
 */
async function checkAll(
  threads: EmailThread[],
  reader: string,
  batchSize: number,
  { signal, onBatch, onProblem }: CheckOptions,
): Promise<void> {
  const queue = chunk(threads, batchSize);
  let retries = 0;
  let refused = 0;

  while (queue.length > 0 && !signal.aborted) {
    const batch = queue.shift()!;
    try {
      const skipped = await checkBatch(batch, reader, signal);
      if (skipped.length > 0) queue.push(skipped);
      retries = 0;
      refused = 0;
      onBatch();
    } catch (error) {
      if (signal.aborted) return;

      if (isAboutContent(error)) {
        if (batch.length > 1) {
          // One mail may spoil the answer for the others
          queue.unshift(...chunk(batch, Math.ceil(batch.length / 2)));
          continue;
        }
        if (++refused > MAX_REFUSED) throw error;
        save(batch[0]!, { status: 'unsure' });
        onBatch();
        continue;
      }

      const wait = RETRY_DELAYS_MS[retries++];
      if (wait === undefined) throw error;
      queue.unshift(batch);
      onProblem(error instanceof Error ? error.message : String(error));
      await delay(wait);
    }
  }
}

export async function checkAsks(
  threads: EmailThread[],
  reader: string,
  options: CheckOptions,
): Promise<void> {
  const provider = getActiveProviderName();
  const release = provider === 'local' ? await acquireAI(options.signal) : null;

  try {
    await checkAll(threads, reader, BATCH_SIZE[provider], options);
  } finally {
    release?.();
    if (provider === 'local') releaseLocalProvider().catch(() => {});
  }
}
