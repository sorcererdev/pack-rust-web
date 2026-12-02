-- The tables of TodoList, as approved for it (its record in .sorcerer/spellbook/records/
-- keeps them): the root's first, each child after its parent. A child's rows go with its parent's
-- (ON DELETE CASCADE); a row another aggregate points at cannot be deleted while it does. A
-- part has one row per place in its list (UNIQUE parent, position), or one per parent, and that
-- index serves the joins on the parent column too. Table and column names are quoted, so one
-- may be named like an SQL word; a table name must still be new to the database.
CREATE TABLE "todo_lists" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "owner_id" TEXT NOT NULL REFERENCES "users" ("id"),
    "title" TEXT NOT NULL,
    "due_on" TEXT,
    "tag_id" TEXT NOT NULL REFERENCES "tags" ("tag_key")
);
CREATE INDEX "todo_lists_by_owner_id" ON "todo_lists" ("owner_id");
CREATE INDEX "todo_lists_by_tag_id" ON "todo_lists" ("tag_id");

CREATE TABLE "items" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "list_id" TEXT NOT NULL REFERENCES "todo_lists" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "text" TEXT NOT NULL,
    "done" INTEGER NOT NULL,
    "blocker_kind" TEXT,
    "blocker_until_day" TEXT,
    "blocker_waiting_on_tag_id" TEXT REFERENCES "tags" ("tag_key"),
    "window_present" INTEGER NOT NULL,
    "window_note" TEXT,
    "window_span_from" TEXT,
    "window_span_until" TEXT,
    UNIQUE ("list_id", "position")
);
CREATE INDEX "items_by_blocker_waiting_on_tag_id" ON "items" ("blocker_waiting_on_tag_id");

CREATE TABLE "estimates" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "item_id" TEXT NOT NULL REFERENCES "items" ("id") ON DELETE CASCADE,
    "amount" INTEGER NOT NULL,
    "unit" TEXT NOT NULL,
    "category_id" TEXT NOT NULL REFERENCES "tags" ("tag_key"),
    UNIQUE ("item_id")
);
CREATE INDEX "estimates_by_category_id" ON "estimates" ("category_id");

CREATE TABLE "item_labels" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "item_id" TEXT NOT NULL REFERENCES "items" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "value" TEXT NOT NULL,
    UNIQUE ("item_id", "position")
);

CREATE TABLE "steps" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "item_id" TEXT NOT NULL REFERENCES "items" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "text" TEXT NOT NULL,
    "effort_amount" INTEGER NOT NULL,
    "effort_unit" TEXT NOT NULL,
    "hold_present" INTEGER NOT NULL,
    "hold_reason_kind" TEXT,
    "hold_reason_until_day" TEXT,
    "hold_reason_waiting_on_tag_id" TEXT REFERENCES "tags" ("tag_key"),
    "remark_present" INTEGER NOT NULL,
    "remark_text" TEXT,
    "remark_on" TEXT,
    UNIQUE ("item_id", "position")
);
CREATE INDEX "steps_by_hold_reason_waiting_on_tag_id" ON "steps" ("hold_reason_waiting_on_tag_id");
