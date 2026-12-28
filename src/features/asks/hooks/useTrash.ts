import { gmailKeys, restoreToInbox, trashThread } from '@/src/features/gmail';
import type { EmailThread } from '@/src/shared/types';
import { useQueryClient } from '@tanstack/react-query';
import { useCallback, useState } from 'react';
import { changeAll } from '../services/changeAll';
import type { UndoNotice } from './useUndoNotice';

/** From so many mails on it takes long enough to show how far it is. */
const COUNT_FROM = 50;

const countMails = (count: number) =>
  count === 1 ? '1 mail' : `${count} mails`;

const countFailed = (results: boolean[]) =>
  results.filter((isDone) => !isDone).length;

/** Moves threads to the trash at once, with a way back. */
export function useTrash(
  accountId: string,
  show: (notice: UndoNotice) => void,
) {
  const queryClient = useQueryClient();
  // Gone from the screen before Gmail answers
  const [hidden, setHidden] = useState<ReadonlyMap<string, EmailThread>>(
    new Map(),
  );

  const trash = useCallback(
    (threads: EmailThread[], more?: UndoNotice['more']) => {
      const ids = threads.map(({ id }) => id);
      const isLong = ids.length >= COUNT_FROM;
      let isStopped = false;

      const refresh = () =>
        queryClient.invalidateQueries({
          queryKey: gmailKeys.threads(accountId),
        });
      const reveal = () =>
        setHidden((prev) => {
          const next = new Map(prev);
          ids.forEach((id) => next.delete(id));
          return next;
        });
      const showCount = (message: string) =>
        isLong
          ? (done: number) =>
              show({
                message: `${message} ${done} of ${ids.length}`,
                undo: isStopped ? undefined : undo,
                isLasting: true,
              })
          : undefined;

      const undo = async () => {
        isStopped = true;
        const trashedIds = await trashed;
        const results = await changeAll(trashedIds, restoreToInbox, {
          onProgress: showCount('Bringing back'),
        });
        await refresh();
        const failed = countFailed(results);
        if (failed > 0) {
          show({ message: `Could not bring back ${countMails(failed)}` });
        } else if (isLong) {
          show({ message: `${countMails(results.length)} brought back` });
        }
      };

      setHidden(
        (prev) => new Map([...prev, ...threads.map((t) => [t.id, t] as const)]),
      );
      const done = {
        message: `${countMails(ids.length)} moved to trash`,
        more,
        undo,
      };
      if (!isLong) show(done);

      const trashed = changeAll(ids, trashThread, {
        onProgress: showCount('Deleting'),
        isStopped: () => isStopped,
      }).then(async (results) => {
        await refresh();
        reveal();
        const failed = countFailed(results);
        if (failed > 0) {
          show({ message: `Could not delete ${countMails(failed)}` });
        } else if (isLong && !isStopped) {
          show(done);
        }
        return ids.filter((_, index) => results[index]);
      });
    },
    [accountId, queryClient, show],
  );

  return { hidden, trash };
}
