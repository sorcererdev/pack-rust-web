-- The tables of TodoList, as approved for it (its record in .sorcerer/spellbook/records/
-- keeps them): the root's first, each child after its parent. A child's rows go with its parent's
-- (ON DELETE CASCADE); a row another aggregate points at cannot be deleted while it does. A
-- part has one row per place in its list (UNIQUE parent, position), or one per parent, and that
-- index serves the joins on the parent column too. Column names are quoted, so a field may be
-- named like an SQL word.
CREATE TABLE todo_lists (
    "id" TEXT PRIMARY KEY NOT NULL,
    "owner_id" TEXT NOT NULL REFERENCES users (id),
    "title" TEXT NOT NULL,
    "due_on" TEXT,
    "tag_id" TEXT NOT NULL REFERENCES tags (id)
);
CREATE INDEX todo_lists_by_owner_id ON todo_lists ("owner_id");
CREATE INDEX todo_lists_by_tag_id ON todo_lists ("tag_id");

CREATE TABLE items (
    "id" TEXT PRIMARY KEY NOT NULL,
    "list_id" TEXT NOT NULL REFERENCES todo_lists ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "text" TEXT NOT NULL,
    "done" INTEGER NOT NULL,
    "estimate_amount" INTEGER,
    "estimate_unit" TEXT,
    "estimate_category_id" TEXT REFERENCES tags (id),
    "blocker_kind" TEXT,
    "blocker_until_day" TEXT,
    "blocker_waiting_on_tag_id" TEXT REFERENCES tags (id),
    UNIQUE ("list_id", "position")
);
CREATE INDEX items_by_estimate_category_id ON items ("estimate_category_id");
CREATE INDEX items_by_blocker_waiting_on_tag_id ON items ("blocker_waiting_on_tag_id");

CREATE TABLE steps (
    "id" TEXT PRIMARY KEY NOT NULL,
    "item_id" TEXT NOT NULL REFERENCES items ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "text" TEXT NOT NULL,
    UNIQUE ("item_id", "position")
);
