-- The tables of Workout, as approved for it (its record in .sorcerer/spellbook/records/
-- keeps them): the root's first, each child after its parent. A child's rows go with its parent's
-- (ON DELETE CASCADE); a row another aggregate points at cannot be deleted while it does. A
-- part has one row per place in its list (UNIQUE parent, position), or one per parent, and that
-- index serves the joins on the parent column too. Table and column names are quoted, so one
-- may be named like an SQL word; a table name must still be new to the database.
CREATE TABLE "workouts" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "owner_id" TEXT NOT NULL REFERENCES "users" ("id"),
    "performed_on" TEXT NOT NULL
);
CREATE INDEX "workouts_by_owner_id" ON "workouts" ("owner_id");

CREATE TABLE "entries" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "workout_id" TEXT NOT NULL REFERENCES "workouts" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "exercise_id" TEXT NOT NULL REFERENCES "exercises" ("id"),
    UNIQUE ("workout_id", "position")
);
CREATE INDEX "entries_by_exercise_id" ON "entries" ("exercise_id");

CREATE TABLE "sets" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "entry_id" TEXT NOT NULL REFERENCES "entries" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "reps" INTEGER NOT NULL,
    "weight" REAL NOT NULL,
    UNIQUE ("entry_id", "position")
);
