-- Add fields to bodyweight. A required column takes its kind's default in the rows already
-- there; an optional one is NULL in them.
ALTER TABLE bodyweight ADD COLUMN "note" TEXT;
ALTER TABLE bodyweight ADD COLUMN "fasted" INTEGER NOT NULL DEFAULT 0;
