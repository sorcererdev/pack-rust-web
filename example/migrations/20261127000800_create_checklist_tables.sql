-- The tables of Checklist, as approved for it (its record in .sorcerer/spellbook/records/
-- keeps them): the root's first, each child after its parent. A child's rows go with its parent's
-- (ON DELETE CASCADE); a row another aggregate points at cannot be deleted while it does. A
-- part has one row per place in its list (UNIQUE parent, position), or one per parent, and that
-- index serves the joins on the parent column too. Table and column names are quoted, so one
-- may be named like an SQL word; a table name must still be new to the database.
CREATE TABLE "checklists" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "title" TEXT NOT NULL,
    "tag_id" TEXT NOT NULL REFERENCES "tags" ("tag_key")
);
CREATE INDEX "checklists_by_tag_id" ON "checklists" ("tag_id");

CREATE TABLE "sections" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "checklist_id" TEXT NOT NULL REFERENCES "checklists" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "heading" TEXT NOT NULL,
    "note" TEXT,
    "time_box_present" INTEGER NOT NULL,
    "time_box_minutes" INTEGER,
    "time_box_strict" INTEGER,
    UNIQUE ("checklist_id", "position")
);

CREATE TABLE "section_keywords" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "section_id" TEXT NOT NULL REFERENCES "sections" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "value" TEXT NOT NULL,
    UNIQUE ("section_id", "position")
);

CREATE TABLE "actions" (
    "id" TEXT PRIMARY KEY NOT NULL,
    "section_id" TEXT NOT NULL REFERENCES "sections" ("id") ON DELETE CASCADE,
    "position" INTEGER NOT NULL,
    "text" TEXT NOT NULL,
    "check" TEXT NOT NULL,
    "needs_kind" TEXT NOT NULL,
    "needs_work_of_tag_id" TEXT REFERENCES "tags" ("tag_key"),
    "needs_supplies_amount_count" INTEGER,
    "needs_supplies_amount_unit" TEXT,
    UNIQUE ("section_id", "position")
);
CREATE INDEX "actions_by_needs_work_of_tag_id" ON "actions" ("needs_work_of_tag_id");
