-- Exercises: one row per exercise, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE exercises (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "name" TEXT NOT NULL,
    "muscle_group" TEXT,
    "notes" TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX exercises_by_user ON exercises (user_id);
-- A person gives each exercise its own name; two people may share one.
CREATE UNIQUE INDEX exercises_name_per_person ON exercises (user_id, "name");
