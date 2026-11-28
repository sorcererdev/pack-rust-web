-- Workouts: one row per workout, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE workouts (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "performed_on" TEXT NOT NULL,
    "started_at" TEXT,
    "notes" TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX workouts_by_user ON workouts (user_id);
