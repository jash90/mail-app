import { AppState, type AppStateStatus } from 'react-native';
import { performIncrementalSync, performFullSync, syncNextPage } from './sync';
import {
  getSyncState,
  upsertSyncState,
} from '@/src/shared/db/repositories/syncState';
import { rebuildFTSIndex } from '@/src/shared/db/repositories/search';
import { acquireNetwork } from '@/src/shared/services/resourceLock';
import { queryClient } from '@/src/shared/services/queryClient';
import { gmailKeys } from './queryKeys';
import { Sentry } from '@/src/shared/services/sentry';

/** Callback to reset FTS search verification flag after rebuild. Injected by the app layer. */
let onFtsRebuilt: (() => void) | null = null;

const INCREMENTAL_SYNC_INTERVAL_MS = 2 * 60 * 1000; // 2 minutes
const PAGE_SYNC_DELAY_MS = 1_500; // delay between page fetches to avoid rate limits
const MAX_PAGINATION_RETRIES = 2;

type SyncStatus = 'idle' | 'syncing' | 'paginating' | 'stopped';

let status: SyncStatus = 'stopped';
let accountId: string | null = null;
let intervalId: ReturnType<typeof setInterval> | null = null;
let appStateSubscription: ReturnType<typeof AppState.addEventListener> | null =
  null;
let pageSyncTimeout: ReturnType<typeof setTimeout> | null = null;
let paginationRetries = 0;
let paginationSyncedTotal = 0;

/**
 * Refresh the UI after a sync. The search index and contact importance read the
 * whole mailbox, so while older pages are still arriving only the list updates.
 */
function invalidateCaches({ isPartial = false } = {}) {
  if (!accountId) return;
  queryClient.invalidateQueries({ queryKey: gmailKeys.threads(accountId) });
  if (isPartial) return;

  rebuildFTSIndex(accountId);
  onFtsRebuilt?.();
  queryClient.invalidateQueries({
    queryKey: ['contact-importance', accountId],
  });
}

/** Run a single sync cycle: incremental (or full if first time), then paginate remaining pages. */
async function runSyncCycle(): Promise<void> {
  if (!accountId || status === 'syncing') return;

  // Allow incremental sync to run even during pagination
  const wasPaginating = status === 'paginating';
  status = 'syncing';

  const releaseNetwork = await acquireNetwork();
  try {
    const state = getSyncState(accountId);
    const result = state?.history_id
      ? await performIncrementalSync(accountId, state)
      : await performFullSync(accountId);

    upsertSyncState(accountId, result.new_sync_state);

    if (result.synced_threads > 0 || result.synced_messages > 0) {
      invalidateCaches();
    }

    // Start or resume pagination if there are more pages
    if (result.new_sync_state.next_page_token) {
      status = 'paginating';
      paginationRetries = 0;
      paginationSyncedTotal = 0;
      schedulePaginationStep();
    } else if (wasPaginating) {
      // Was paginating but sync cleared the token — done
      status = 'idle';
    } else {
      status = 'idle';
    }
  } catch (e) {
    console.warn('[SyncManager] Sync cycle failed:', e);
    Sentry.addBreadcrumb({
      category: 'sync',
      message: 'Sync cycle failed',
      level: 'warning',
    });
    status = wasPaginating ? 'paginating' : 'idle';
    // If was paginating, resume pagination
    if (wasPaginating) schedulePaginationStep();
  } finally {
    releaseNetwork();
  }
}

/** Fetch one page of older threads, then schedule next if more remain. */
async function paginationStep(): Promise<void> {
  if (!accountId || status !== 'paginating') return;

  const releaseNetwork = await acquireNetwork();
  try {
    const result = await syncNextPage(accountId, {
      acceptPartial: paginationRetries === MAX_PAGINATION_RETRIES,
    });
    upsertSyncState(accountId, result.new_sync_state);

    const hasMorePages = !!result.new_sync_state.next_page_token;
    paginationSyncedTotal += result.synced_threads;
    if (result.synced_threads > 0 && hasMorePages) {
      invalidateCaches({ isPartial: true });
    }

    if (!result.success) {
      throw new Error(result.errors[0] ?? 'Page sync failed');
    }
    paginationRetries = 0; // reset on success

    if (hasMorePages) {
      schedulePaginationStep();
    } else {
      // All pages fetched — rebuild FTS once at the end
      status = 'idle';
      invalidateCaches();
    }
  } catch (e) {
    paginationRetries++;
    if (paginationRetries <= MAX_PAGINATION_RETRIES) {
      console.warn(
        `[SyncManager] Pagination failed (retry ${paginationRetries}/${MAX_PAGINATION_RETRIES}):`,
        e,
      );
      // Retry with longer delay
      pageSyncTimeout = setTimeout(
        paginationStep,
        PAGE_SYNC_DELAY_MS * (paginationRetries + 1),
      );
    } else {
      console.warn(
        '[SyncManager] Pagination failed after retries, will resume on next sync cycle',
      );
      status = 'idle';
      // Rebuild FTS with whatever we have so far
      if (paginationSyncedTotal > 0) {
        invalidateCaches();
      }
    }
  } finally {
    releaseNetwork();
  }
}

function schedulePaginationStep() {
  pageSyncTimeout = setTimeout(paginationStep, PAGE_SYNC_DELAY_MS);
}

function handleAppStateChange(nextState: AppStateStatus) {
  if (nextState === 'active') {
    startPeriodicSync();
    runSyncCycle();
  } else {
    stopPeriodicSync();
  }
}

function startPeriodicSync() {
  if (intervalId) return;
  intervalId = setInterval(runSyncCycle, INCREMENTAL_SYNC_INTERVAL_MS);
}

function stopPeriodicSync() {
  if (intervalId) {
    clearInterval(intervalId);
    intervalId = null;
  }
  if (pageSyncTimeout) {
    clearTimeout(pageSyncTimeout);
    pageSyncTimeout = null;
  }
}

/** Configure a callback invoked after FTS index is rebuilt. */
export function setOnFtsRebuilt(callback: (() => void) | null): void {
  onFtsRebuilt = callback;
}

/** Start the sync manager. Call once after authentication is confirmed. */
export function startSyncManager(id: string): void {
  if (accountId === id && status !== 'stopped') return;

  accountId = id;
  status = 'idle';
  paginationRetries = 0;
  paginationSyncedTotal = 0;

  appStateSubscription?.remove();
  appStateSubscription = AppState.addEventListener(
    'change',
    handleAppStateChange,
  );

  startPeriodicSync();
  runSyncCycle();
}

/** Stop the sync manager. Call on logout. */
export function stopSyncManager(): void {
  status = 'stopped';
  accountId = null;
  paginationRetries = 0;
  paginationSyncedTotal = 0;
  stopPeriodicSync();
  appStateSubscription?.remove();
  appStateSubscription = null;
}

/** Trigger an immediate sync (e.g. pull-to-refresh). Returns when done. */
export async function triggerManualSync(): Promise<void> {
  if (status === 'syncing') return;
  // runSyncCycle already acquires the network lock internally
  await runSyncCycle();
}

/** Get current sync manager status. */
export function getSyncManagerStatus(): SyncStatus {
  return status;
}
