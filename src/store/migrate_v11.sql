ALTER TABLE targets ADD COLUMN own_author TEXT;
ALTER TABLE targets ADD COLUMN watch_for_closure INTEGER NOT NULL DEFAULT 0 CHECK (watch_for_closure IN (0,1));
ALTER TABLE targets ADD COLUMN own_discarded INTEGER NOT NULL DEFAULT 0 CHECK (own_discarded IN (0,1));
