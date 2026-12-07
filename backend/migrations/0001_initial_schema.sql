-- Initial schema. Reference data (seeded, read-only) first, then the user's data.
-- Every user-owned table hangs off users(id); writes lock the user's row first (AGENTS.md).
-- Constraints are the last line of defense: levels 1–5, years 0–60, one active goal per user,
-- unique path version numbers, one progress row per user and skill.

-- ── Reference data ──────────────────────────────────────────────────────────────────────────

-- Graph skills (UUID v5 from "skill:<graph_id>", source graph) and custom skills (UUID v7).
-- graph_id and parent_graph_id are provenance only; parent_id is the runtime link.
CREATE TABLE skills (
    id              uuid PRIMARY KEY,
    name            text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    kind            text NOT NULL DEFAULT 'skill'
                    CHECK (kind IN ('language', 'platform', 'group', 'minor', 'skill')),
    source          text NOT NULL CHECK (source IN ('graph', 'custom')),
    graph_id        integer UNIQUE,
    parent_graph_id integer,
    parent_id       uuid REFERENCES skills (id) ON DELETE SET NULL,
    description     text CHECK (char_length(description) <= 2000),
    created_by      uuid,
    created_at      timestamptz NOT NULL DEFAULT now(),
    CHECK ((source = 'graph') = (graph_id IS NOT NULL)),
    CHECK (parent_id IS DISTINCT FROM id)
);
-- Missing skills are matched by name before a custom one is created: never a duplicate.
CREATE UNIQUE INDEX skills_name_unique ON skills (lower(name));
CREATE INDEX skills_parent ON skills (parent_id);

-- An edge A → B always means "learn A before B".
CREATE TABLE skill_relations (
    from_skill_id uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    to_skill_id   uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    kind          text NOT NULL CHECK (kind IN ('prerequisite', 'related', 'category')),
    PRIMARY KEY (from_skill_id, to_skill_id),
    CHECK (from_skill_id <> to_skill_id)
);
CREATE INDEX skill_relations_to ON skill_relations (to_skill_id);

-- The 16 STACK_TIERS.md rows (the home languages) and the distance from each to a goal language.
CREATE TABLE stack_tiers (
    stack             text PRIMARY KEY,
    language_skill_id uuid REFERENCES skills (id),
    -- Deferred: a reordered seed list may swap positions inside one statement.
    position          smallint NOT NULL UNIQUE DEFERRABLE INITIALLY DEFERRED
);

CREATE TABLE stack_distances (
    from_stack  text NOT NULL REFERENCES stack_tiers (stack) ON DELETE CASCADE,
    to_language text NOT NULL,
    distance    text NOT NULL CHECK (distance IN ('close', 'medium', 'far')),
    PRIMARY KEY (from_stack, to_language)
);

-- General job titles (never stack-specific); also the roles a goal can aim for.
CREATE TABLE job_titles (
    title    text PRIMARY KEY CHECK (char_length(title) BETWEEN 1 AND 80),
    position smallint NOT NULL UNIQUE DEFERRABLE INITIALLY DEFERRED
);

-- ── Users and their profile ─────────────────────────────────────────────────────────────────

-- The study plan and the AI assistance switch are the user's settings.
CREATE TABLE users (
    id              uuid PRIMARY KEY,
    name            text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    home_stack      text CHECK (char_length(home_stack) <= 120),
    ai_assistance   boolean NOT NULL DEFAULT true,
    study_hours     real NOT NULL DEFAULT 1 CHECK (study_hours > 0 AND study_hours <= 12),
    study_days      smallint[] NOT NULL DEFAULT '{1,2,3,4,5}'
                    CHECK (cardinality(study_days) BETWEEN 1 AND 7
                    AND study_days <@ '{0,1,2,3,4,5,6}'::smallint[]),
    plan_started_on date NOT NULL DEFAULT current_date,
    created_at      timestamptz NOT NULL DEFAULT now()
);

ALTER TABLE skills
    ADD CONSTRAINT skills_created_by FOREIGN KEY (created_by) REFERENCES users (id) ON DELETE CASCADE;

-- No accounts yet (auth is decided at the end): the newest open session is "current".
CREATE TABLE sessions (
    id         uuid PRIMARY KEY,
    user_id    uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    created_at timestamptz NOT NULL DEFAULT now(),
    ended_at   timestamptz
);

CREATE TABLE user_skills (
    user_id  uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    skill_id uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    level    smallint NOT NULL CHECK (level BETWEEN 1 AND 5),
    years    smallint NOT NULL CHECK (years BETWEEN 0 AND 60),
    added_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (user_id, skill_id)
);

CREATE TABLE user_roles (
    id            uuid PRIMARY KEY,
    user_id       uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    title         text NOT NULL REFERENCES job_titles (title),
    company       text NOT NULL DEFAULT '' CHECK (char_length(company) <= 80),
    start_year    smallint NOT NULL CHECK (start_year BETWEEN 1950 AND 2100),
    end_year      smallint CHECK (end_year >= start_year AND end_year <= 2100),
    imported_from text CHECK (char_length(imported_from) <= 200)
);

CREATE TABLE user_projects (
    id                uuid PRIMARY KEY,
    user_id           uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    user_role_id      uuid REFERENCES user_roles (id) ON DELETE SET NULL,
    name              text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    summary           text NOT NULL DEFAULT '' CHECK (char_length(summary) <= 2000),
    start_year        smallint CHECK (start_year BETWEEN 1950 AND 2100),
    end_year          smallint CHECK (end_year >= start_year AND end_year <= 2100),
    from_user_goal_id uuid
);

CREATE TABLE user_role_skills (
    user_role_id uuid NOT NULL REFERENCES user_roles (id) ON DELETE CASCADE,
    skill_id     uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    PRIMARY KEY (user_role_id, skill_id)
);

CREATE TABLE user_project_skills (
    user_project_id uuid NOT NULL REFERENCES user_projects (id) ON DELETE CASCADE,
    skill_id        uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    PRIMARY KEY (user_project_id, skill_id)
);

-- ── Goal, gap and path ──────────────────────────────────────────────────────────────────────

CREATE TABLE user_goals (
    id          uuid PRIMARY KEY,
    user_id     uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    kind        text NOT NULL CHECK (kind IN ('role', 'project', 'stack')),
    title       text NOT NULL CHECK (char_length(title) BETWEEN 1 AND 120),
    stack_id    text CHECK (char_length(stack_id) <= 120),
    role_title  text REFERENCES job_titles (title),
    description text CHECK (char_length(description) <= 2000),
    active      boolean NOT NULL DEFAULT true,
    finished_at timestamptz,
    created_at  timestamptz NOT NULL DEFAULT now(),
    CHECK (kind <> 'project' OR description IS NOT NULL),
    CHECK (kind <> 'role' OR role_title IS NOT NULL),
    CHECK (kind <> 'stack' OR stack_id IS NOT NULL)
);
CREATE UNIQUE INDEX user_goals_one_active_per_user ON user_goals (user_id) WHERE active;

ALTER TABLE user_projects
    ADD CONSTRAINT user_projects_from_user_goal
    FOREIGN KEY (from_user_goal_id) REFERENCES user_goals (id) ON DELETE SET NULL;

-- Removing a skill sets status = removed (kept for history), never a delete.
CREATE TABLE user_gap_items (
    id                        uuid PRIMARY KEY,
    user_goal_id              uuid NOT NULL REFERENCES user_goals (id) ON DELETE CASCADE,
    skill_id                  uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    target_level              smallint NOT NULL CHECK (target_level BETWEEN 1 AND 5),
    status                    text NOT NULL CHECK (status IN ('suggested', 'approved', 'rejected', 'removed')),
    source                    text NOT NULL CHECK (source IN ('graph', 'ai', 'fallback', 'user')),
    reason                    text CHECK (char_length(reason) <= 2000),
    learn_for_user_role_id    uuid REFERENCES user_roles (id) ON DELETE SET NULL,
    learn_for_user_project_id uuid REFERENCES user_projects (id) ON DELETE SET NULL,
    created_at                timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_goal_id, skill_id)
);

-- A replan inserts a new version; the latest one is active. Finished work is never discarded.
CREATE TABLE user_paths (
    id             uuid PRIMARY KEY,
    user_id        uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    user_goal_id   uuid NOT NULL REFERENCES user_goals (id) ON DELETE CASCADE,
    number         integer NOT NULL CHECK (number >= 1),
    reason         text NOT NULL CHECK (char_length(reason) <= 2000),
    order_source   text NOT NULL CHECK (order_source IN ('ai', 'fallback', 'graph')),
    is_change_seen boolean NOT NULL DEFAULT false,
    created_at     timestamptz NOT NULL DEFAULT now(),
    UNIQUE (user_id, number)
);

CREATE TABLE user_path_steps (
    user_path_id uuid NOT NULL REFERENCES user_paths (id) ON DELETE CASCADE,
    position     smallint NOT NULL CHECK (position >= 1),
    skill_id     uuid NOT NULL REFERENCES skills (id),
    target_level smallint NOT NULL CHECK (target_level BETWEEN 1 AND 5),
    tier         smallint NOT NULL CHECK (tier BETWEEN 0 AND 9),
    hours        numeric(5, 1) NOT NULL CHECK (hours > 0),
    why          text NOT NULL DEFAULT '' CHECK (char_length(why) <= 2000),
    PRIMARY KEY (user_path_id, position),
    UNIQUE (user_path_id, skill_id)
);

-- What a version changed against the one before, with a reason per change.
CREATE TABLE user_path_changes (
    user_path_id uuid NOT NULL REFERENCES user_paths (id) ON DELETE CASCADE,
    skill_id     uuid NOT NULL REFERENCES skills (id),
    kind         text NOT NULL CHECK (kind IN ('add', 'remove', 'level')),
    reason       text NOT NULL CHECK (char_length(reason) <= 2000),
    PRIMARY KEY (user_path_id, skill_id)
);

-- ── Progress ────────────────────────────────────────────────────────────────────────────────

-- Completion is not mastery: the highest level reached per skill; a step is done when it meets
-- the step's target.
CREATE TABLE skill_completions (
    user_id       uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    skill_id      uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    level_reached smallint NOT NULL CHECK (level_reached BETWEEN 1 AND 5),
    done_at       timestamptz,
    PRIMARY KEY (user_id, skill_id)
);

CREATE TABLE skill_checklist_items (
    user_id  uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    skill_id uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    item     smallint NOT NULL CHECK (item BETWEEN 0 AND 9),
    PRIMARY KEY (user_id, skill_id, item)
);

-- ── Cached AI content (generated once, validated; a template is the fallback) ───────────────

-- home_key names what the note bridges from (the user's home language), '' when nothing.
CREATE TABLE skill_contents (
    skill_id     uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    target_level smallint NOT NULL CHECK (target_level BETWEEN 1 AND 5),
    home_key     text NOT NULL DEFAULT '',
    source       text NOT NULL CHECK (source IN ('ai', 'template')),
    content      jsonb NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (skill_id, target_level, home_key)
);

CREATE TABLE skill_explanations (
    skill_id     uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    target_level smallint NOT NULL CHECK (target_level BETWEEN 1 AND 5),
    home_key     text NOT NULL DEFAULT '',
    kind         text NOT NULL CHECK (kind IN ('home', 'example', 'mistakes')),
    answer       jsonb NOT NULL,
    PRIMARY KEY (skill_id, target_level, home_key, kind)
);

-- Five questions (levels 1–5), stored with their answers; the API scores, never the model.
CREATE TABLE skill_quizzes (
    id           uuid PRIMARY KEY,
    skill_id     uuid NOT NULL REFERENCES skills (id) ON DELETE CASCADE,
    target_level smallint NOT NULL CHECK (target_level BETWEEN 1 AND 5),
    home_key     text NOT NULL DEFAULT '',
    questions    jsonb NOT NULL,
    created_at   timestamptz NOT NULL DEFAULT now(),
    UNIQUE (skill_id, target_level, home_key)
);
