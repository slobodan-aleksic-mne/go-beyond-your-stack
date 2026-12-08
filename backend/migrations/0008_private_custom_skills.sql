-- A custom skill is its creator's own: two users can use the same name, and neither sees or
-- loses the other's.
DROP INDEX skills_name_unique;
CREATE UNIQUE INDEX skills_shared_name ON skills (lower(name)) WHERE source <> 'custom';
CREATE UNIQUE INDEX skills_custom_name ON skills (created_by, lower(name)) WHERE source = 'custom';
-- Custom skills from before were shared, and the profiles that used them belong to no browser
-- now (0007). Without a creator nobody sees them, and no one's deletion takes them along.
UPDATE skills SET created_by = NULL WHERE source = 'custom';

-- AI text written before could hold words from one user's project: it is written again.
DELETE FROM skill_contents;
DELETE FROM skill_explanations;
DELETE FROM skill_quizzes;
