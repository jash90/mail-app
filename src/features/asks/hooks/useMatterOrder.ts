import { getActiveProviderName } from '@/src/features/ai';
import { getMatterOrder } from '@/src/shared/db/repositories/askRecords';
import type { EmailThread } from '@/src/shared/types';
import { useQuery } from '@tanstack/react-query';
import type { AskItem } from '../services/askSections';
import { getOrderSignature, orderMatters } from '../services/orderMatters';
import { getAsksKey } from './useAsks';

const RETRY_MS = 10_000;

/**
 * Which asks belong together and come first. Until the AI has answered, and
 * when it cannot, this is the last known order.
 */
export function useMatterOrder(
  accountId: string,
  items: AskItem[],
  proofs: EmailThread[],
  { isReady }: { isReady: boolean },
) {
  const now = new Date();
  const { data } = useQuery({
    queryKey: [
      ...getAsksKey(accountId),
      'order',
      getOrderSignature(items, proofs, now),
    ],
    queryFn: ({ signal }) =>
      orderMatters(accountId, items, proofs, now, signal),
    // Models on the phone lose track of long lists
    enabled: isReady && items.length > 0 && getActiveProviderName() === 'cloud',
    placeholderData: () => getMatterOrder(accountId) ?? undefined,
    staleTime: Infinity,
    retry: 2,
    retryDelay: RETRY_MS,
  });
  return data ?? null;
}
