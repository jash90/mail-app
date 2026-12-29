// Threads as the app keeps them, for the functions that read them.

export const ME = 'me@example.com';
const me = { name: 'Me', email: ME };

/** A thread between the user and the given people, the user first. */
export const thread = (id, people, sentAt, rest = {}) => ({
  id,
  account_id: 'acc',
  provider_thread_id: id,
  subject: id,
  snippet: '',
  participants: [me, ...people],
  last_message_at: sentAt,
  message_count: 1,
  is_read: true,
  is_starred: false,
  is_archived: false,
  is_trashed: false,
  is_newsletter: false,
  is_auto_reply: false,
  label_ids: ['INBOX'],
  created_at: sentAt,
  updated_at: sentAt,
  ...rest,
});
