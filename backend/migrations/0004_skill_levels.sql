-- Completion is not mastery: `level_reached` is progress (it decides which steps are done and
-- only ever rises); `level_set` is the level the user gave a skill a path taught them, from the
-- level dialog on Progress. A path skill never enters user_skills, so the plan keeps its step.
ALTER TABLE skill_completions
    ADD COLUMN level_set smallint CHECK (level_set BETWEEN 1 AND 5);
