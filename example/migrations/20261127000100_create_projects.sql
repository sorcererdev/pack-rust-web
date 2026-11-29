-- Projects: one row per project, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE projects (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "name" TEXT NOT NULL,
    "notes" TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX projects_by_user ON projects (user_id);
-- A person gives each project its own name; two people may share one.
CREATE UNIQUE INDEX projects_name_per_person ON projects (user_id, "name");
