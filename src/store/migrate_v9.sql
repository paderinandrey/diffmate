ALTER TABLE jobs ADD COLUMN reviewer_override TEXT
    CHECK (reviewer_override IN ('grok', 'codex', 'auto'));

ALTER TABLE runs ADD COLUMN reviewer TEXT NOT NULL DEFAULT 'grok'
    CHECK (reviewer IN ('grok', 'codex'));
ALTER TABLE runs ADD COLUMN reviewer_model TEXT NOT NULL DEFAULT 'cli-default';
ALTER TABLE runs ADD COLUMN reviewer_reason TEXT NOT NULL DEFAULT 'legacy';
