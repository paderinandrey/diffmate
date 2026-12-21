CREATE TABLE thread_actions (
  id INTEGER PRIMARY KEY,
  draft_id INTEGER NOT NULL REFERENCES drafts(id),
  thread_id TEXT NOT NULL,
  request TEXT NOT NULL,
  state TEXT NOT NULL CHECK (state IN ('queued', 'checking', 'sending', 'succeeded', 'failed', 'unknown')),
  message TEXT NOT NULL,
  created_at INTEGER NOT NULL
);
CREATE UNIQUE INDEX active_thread_action ON thread_actions(thread_id)
  WHERE state IN ('queued', 'checking', 'sending');
CREATE UNIQUE INDEX active_draft_action ON thread_actions(draft_id)
  WHERE state IN ('queued', 'checking', 'sending');
CREATE INDEX queued_thread_actions ON thread_actions(id) WHERE state = 'queued';
CREATE INDEX draft_thread_actions ON thread_actions(draft_id, id);
