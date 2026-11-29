-- Add fields to tasks. A required column takes its kind's default in the rows already
-- there; an optional one is NULL in them.
ALTER TABLE tasks ADD COLUMN "notes" TEXT;
ALTER TABLE tasks ADD COLUMN "done" INTEGER NOT NULL DEFAULT 0;
