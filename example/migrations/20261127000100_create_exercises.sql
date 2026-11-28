-- Create exercises. Every table a person's data goes in has user_id TEXT NOT NULL REFERENCES users (id).
CREATE TABLE exercises (
    id TEXT PRIMARY KEY NOT NULL,
    user_id TEXT NOT NULL REFERENCES users (id),
    name TEXT NOT NULL,
    created_at TEXT NOT NULL
);
CREATE INDEX exercises_by_user ON exercises (user_id);
