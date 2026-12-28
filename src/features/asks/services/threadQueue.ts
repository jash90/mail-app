/** Thread IDs hold no commas, so a route parameter can carry a list of them. */
const SEPARATOR = ',';

export const toQueue = (ids: string[]): string => ids.join(SEPARATOR);

/** The thread to read after this one, if the queue goes on. */
export function getNextInQueue(
  queue: string | undefined,
  id: string,
): string | undefined {
  const ids = queue?.split(SEPARATOR) ?? [];
  const index = ids.indexOf(id);
  return index >= 0 ? ids[index + 1] : undefined;
}
