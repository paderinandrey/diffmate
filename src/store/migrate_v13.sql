CREATE TABLE viewed_files (
  draft_id INTEGER NOT NULL REFERENCES drafts (id) ON DELETE CASCADE,
  file_index INTEGER NOT NULL CHECK (file_index >= 0),
  PRIMARY KEY (draft_id, file_index)
) WITHOUT ROWID;
