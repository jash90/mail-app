CREATE VIRTUAL TABLE IF NOT EXISTS email_fts USING fts5(
  thread_id UNINDEXED,
  subject,
  snippet,
  from_name,
  from_email,
  to_emails,
  label_names,
  tokenize='unicode61'
);--> statement-breakpoint
DROP TRIGGER IF EXISTS trg_threads_fts_delete;--> statement-breakpoint
DELETE FROM email_fts;--> statement-breakpoint
INSERT INTO email_fts(rowid, thread_id, subject, snippet, from_name, from_email, to_emails, label_names)
SELECT
  t.rowid,
  t.id,
  replace(replace(t.subject, 'ł', 'l'), 'Ł', 'L'),
  replace(replace(t.snippet, 'ł', 'l'), 'Ł', 'L'),
  replace(replace(coalesce(p.name, ''), 'ł', 'l'), 'Ł', 'L'),
  coalesce(p.email, ''),
  coalesce((
    SELECT group_concat(DISTINCT r.email)
    FROM messages m JOIN message_recipients r ON r.message_id = m.id
    WHERE m.thread_id = t.id
  ), ''),
  replace(replace(coalesce((
    SELECT group_concat(l.name, ' ')
    FROM thread_labels tl JOIN labels l ON l.id = tl.label_id
    WHERE tl.thread_id = t.id
  ), ''), 'ł', 'l'), 'Ł', 'L')
FROM threads t
LEFT JOIN thread_participants tp ON tp.thread_id = t.id AND tp.position = 0
LEFT JOIN participants p ON p.id = tp.participant_id;--> statement-breakpoint
CREATE TRIGGER trg_threads_fts_delete
AFTER DELETE ON threads
BEGIN
  DELETE FROM email_fts WHERE rowid = OLD.rowid;
END;
