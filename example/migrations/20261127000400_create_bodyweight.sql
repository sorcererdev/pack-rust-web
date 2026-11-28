-- Bodyweight: one row per weigh in, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE bodyweight (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "measured_on" TEXT NOT NULL,
    "kg" REAL NOT NULL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX bodyweight_by_user ON bodyweight (user_id);
