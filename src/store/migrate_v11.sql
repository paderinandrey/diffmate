ALTER TABLE targets ADD COLUMN own_author TEXT;
ALTER TABLE targets ADD COLUMN own_discarded INTEGER NOT NULL DEFAULT 0 CHECK (own_discarded IN (0,1));
