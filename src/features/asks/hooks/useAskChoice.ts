import {
  getAskRecords,
  saveAskRecord,
} from '@/src/shared/db/repositories/askRecords';
import type { EmailThread } from '@/src/shared/types';
import type { AskRecord } from '@/src/shared/types/asks';
import { useQueryClient } from '@tanstack/react-query';
import { useCallback } from 'react';
import { getAsksKey } from './useAsks';
import type { UndoNotice } from './useUndoNotice';

const MESSAGES: Record<NonNullable<AskRecord['choice']>, string> = {
  done: 'Done',
  dismissed: 'Not a task',
  added: 'Added to your list',
};

/** Saves what the user decided about the mails of a matter, with a way back. */
export function useAskChoice(
  accountId: string,
  show: (notice: UndoNotice) => void,
) {
  const queryClient = useQueryClient();

  return useCallback(
    (threads: EmailThread[], choice: NonNullable<AskRecord['choice']>) => {
      const saved = getAskRecords(threads.map(({ id }) => id));
      const previous = threads.map(({ id, last_message_at }) => ({
        id,
        record: saved.get(id) ?? {
          verdict: { status: 'info' as const },
          lastMessageAt: last_message_at,
        },
      }));
      const save = (changes: Pick<AskRecord, 'choice'>) => {
        previous.forEach(({ id, record }) =>
          saveAskRecord(id, { ...record, ...changes }),
        );
        queryClient.invalidateQueries({ queryKey: getAsksKey(accountId) });
      };

      save({ choice });
      show({ message: MESSAGES[choice], undo: () => save({}) });
    },
    [accountId, queryClient, show],
  );
}
