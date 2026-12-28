import type { EmailThread } from '@/src/shared/types';
import { useCallback, useEffect, useRef, useState } from 'react';
import { checkAsks } from '../services/checkAsks';

const versionOf = ({ id, last_message_at }: EmailThread) =>
  `${id}:${last_message_at}`;

/** Has the AI read pending threads while the view is open, each of them once. */
export function useAskChecks(
  pending: EmailThread[],
  reader: string,
  onBatch: () => void,
) {
  const [isChecking, setIsChecking] = useState(false);
  const [problem, setProblem] = useState<string | null>(null);
  const [attempt, setAttempt] = useState(0);
  const tried = useRef(new Set<string>());
  const controller = useRef<AbortController | null>(null);

  useEffect(() => {
    const untried = pending.filter((t) => !tried.current.has(versionOf(t)));
    if (untried.length === 0 || controller.current) return;

    untried.forEach((thread) => tried.current.add(versionOf(thread)));
    const run = new AbortController();
    controller.current = run;
    setIsChecking(true);
    setProblem(null);
    checkAsks(untried, reader, {
      signal: run.signal,
      onBatch: () => {
        setProblem(null);
        onBatch();
      },
      onProblem: setProblem,
    })
      .catch((error) => {
        const message = error instanceof Error ? error.message : String(error);
        console.error('[useAskChecks] Check failed:', message);
        setProblem(message);
      })
      .finally(() => {
        controller.current = null;
        if (!run.signal.aborted) setIsChecking(false);
      });
  }, [pending, reader, onBatch, isChecking, attempt]);

  useEffect(() => () => controller.current?.abort(), []);

  const retry = useCallback(() => {
    tried.current.clear();
    setAttempt((count) => count + 1);
  }, []);

  return { isChecking, problem, retry };
}
