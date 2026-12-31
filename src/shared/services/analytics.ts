import { mirrorEvent } from './kateTelemetry';
import { posthog } from './posthog';

// With the SDK installed, its before_send callback owns the single copy.
// Standalone reporting only includes explicit events, never identification.
function capture(event: string, properties?: Record<string, string | number>) {
  if (!posthog) {
    mirrorEvent({ event, properties });
    return;
  }
  if (properties) posthog.capture(event, properties);
  else posthog.capture(event);
}

export const analytics = {
  // Auth events
  login(userId: string, email: string) {
    posthog?.identify(userId, { email });
    capture('user_logged_in');
  },

  logout() {
    capture('user_logged_out');
    posthog?.reset();
  },

  // Email events
  threadOpened(threadId: string) {
    capture('thread_opened', { thread_id: threadId });
  },

  threadTrashed(threadId: string) {
    capture('thread_trashed', { thread_id: threadId });
  },

  emailComposed() {
    capture('email_compose_started');
  },

  emailSent() {
    capture('email_sent');
  },

  replySent(threadId: string) {
    capture('reply_sent', { thread_id: threadId });
  },

  // AI events
  aiReplyGenerated(threadId: string) {
    capture('ai_reply_generated', { thread_id: threadId });
  },

  aiEmailGenerated() {
    capture('ai_email_generated');
  },

  summaryRequested(threadCount: number) {
    capture('summary_requested', { thread_count: threadCount });
  },

  // Batch actions
  batchTrashed(count: number) {
    capture('batch_threads_trashed', { count });
  },

  batchArchived(count: number) {
    capture('batch_threads_archived', { count });
  },

  batchMarkedAsRead(count: number) {
    capture('batch_threads_marked_as_read', { count });
  },

  // Sync events
  inboxRefreshed() {
    capture('inbox_refreshed');
  },

  // Navigation
  screenViewed(screenName: string) {
    if (posthog) posthog.screen(screenName);
    else mirrorEvent({ event: '$screen', properties: { screen: screenName } });
  },
} as const;
