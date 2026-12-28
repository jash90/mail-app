import type { EmailThread } from '@/src/shared/types';
import type { Matter } from '@/src/shared/types/asks';

const text = (value: unknown) =>
  typeof value === 'string' && value.trim() ? value.trim() : null;

const parse = (json: string): unknown => {
  try {
    return JSON.parse(json);
  } catch {
    return null;
  }
};

/** A quote inside a title breaks one matter, which must not cost the others. */
function readItems(answer: string): unknown[] {
  const list = parse(
    answer.slice(answer.indexOf('['), answer.lastIndexOf(']') + 1),
  );
  if (Array.isArray(list)) return list;
  return (answer.match(/\{[^{}]*\}/g) ?? []).map(parse);
}

/** A receipt from before the reminder does not settle it. */
const isNewer = (
  proof: EmailThread | undefined,
  threads: EmailThread[],
): proof is EmailThread =>
  proof !== undefined &&
  threads.every((t) => t.last_message_at < proof.last_message_at);

/**
 * Read the answer to buildMatterMessages. Every thread is used once at most,
 * and threads the AI left out are missing. Null when nothing can be read.
 */
export function parseMatters(
  answer: string,
  threads: EmailThread[],
  proofs: EmailThread[],
): Matter[] | null {
  const items = readItems(answer);

  const left = new Set(threads);
  const matters: Matter[] = [];
  for (const item of items) {
    if (typeof item !== 'object' || item === null) continue;
    const { ids, title, effect, urgent, settledBy } = item as Record<
      string,
      unknown
    >;
    const own = (Array.isArray(ids) ? ids : [])
      .map((id) => threads[Number(id) - 1])
      .filter((t): t is EmailThread => t !== undefined && left.delete(t));
    if (own.length === 0) continue;
    const proof = proofs[Number(settledBy) - 1];
    matters.push({
      threadIds: own.map(({ id }) => id),
      title: text(title),
      effect: text(effect),
      isUrgent: urgent === true,
      settledBy: isNewer(proof, own) ? proof.subject : null,
    });
  }
  return matters.length > 0 ? matters : null;
}
