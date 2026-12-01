-- The tables of Note, as approved for it (its record in .sorcerer/spellbook/records/
-- keeps them): the root's first, each child after its parent. A child's rows go with its parent's
-- (ON DELETE CASCADE); a row another aggregate points at cannot be deleted while it does. A
-- part has one row per place in its list (UNIQUE parent, position), or one per parent, and that
-- index serves the joins on the parent column too. Table and column names are quoted, so one
-- may be named like an SQL word; a table name must still be new to the database.
CREATE TABLE "notes" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "owner_id" TEXT NOT NULL REFERENCES "users" ("id"),
    "text" TEXT NOT NULL,
    "list_id" TEXT NOT NULL REFERENCES "todo_lists" ("id")
);
CREATE INDEX "notes_by_owner_id" ON "notes" ("owner_id");
CREATE INDEX "notes_by_list_id" ON "notes" ("list_id");
