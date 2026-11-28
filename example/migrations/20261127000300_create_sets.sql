-- Sets: one row per set, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE sets (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "workout_id" TEXT NOT NULL REFERENCES workouts (id) ON DELETE CASCADE,
    "exercise_id" TEXT NOT NULL REFERENCES exercises (id) ON DELETE CASCADE,
    "reps" INTEGER NOT NULL,
    "weight_kg" REAL NOT NULL,
    "rpe" REAL,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX sets_by_user ON sets (user_id);
