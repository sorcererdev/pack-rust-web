-- Milestones: one row per milestone, each a person's own. Field columns are
-- quoted, so a field may be named like an SQL word.
CREATE TABLE milestones (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    "project_id" TEXT NOT NULL REFERENCES projects (id) ON DELETE CASCADE,
    "title" TEXT NOT NULL,
    "due_on" TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
CREATE INDEX milestones_by_user ON milestones (user_id);
