-- Every goal keeps its own path (D16): version numbers count per goal, a switch back brings its
-- path back. A version stores what its change meant (the diff Progress lists). The capstone is
-- a step with no study hours. A skill added after the path was finished follows the capstone.
ALTER TABLE user_paths DROP CONSTRAINT user_paths_user_id_number_key;
ALTER TABLE user_paths ADD CONSTRAINT user_paths_goal_number_key UNIQUE (user_goal_id, number);
ALTER TABLE user_paths ADD COLUMN diff jsonb NOT NULL DEFAULT '{}';
ALTER TABLE user_path_steps DROP CONSTRAINT user_path_steps_hours_check;
ALTER TABLE user_path_steps ADD CONSTRAINT user_path_steps_hours_check CHECK (hours >= 0);
ALTER TABLE user_gap_items ADD COLUMN after_capstone boolean NOT NULL DEFAULT false;
CREATE INDEX user_goals_user ON user_goals (user_id, created_at);
-- A version's diff lives in user_paths.diff, so the change rows of 0001 are not used.
DROP TABLE user_path_changes;
