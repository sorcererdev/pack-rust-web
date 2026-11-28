-- A person names each exercise once: create_exercise and update_exercise turn the conflict into
-- a message on the name.
CREATE UNIQUE INDEX exercises_name_per_person ON exercises (user_id, "name");
