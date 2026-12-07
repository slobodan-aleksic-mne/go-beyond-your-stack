-- A custom skill's draft (route 26): the AI's proposal, the labelled template, or the user's
-- own words. A gap item for a custom skill points at the draft its step is built from.
-- Prerequisites are graph skills, kept as three parallel arrays (id, name, reason).
CREATE TABLE user_custom_skill_drafts (
    id                    uuid PRIMARY KEY,
    user_id               uuid NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    name                  text NOT NULL CHECK (char_length(name) BETWEEN 1 AND 80),
    source                text NOT NULL CHECK (source IN ('ai', 'fallback', 'user')),
    description           text NOT NULL CHECK (char_length(description) BETWEEN 1 AND 2000),
    prerequisite_ids      uuid[] NOT NULL,
    prerequisite_names    text[] NOT NULL,
    prerequisite_reasons  text[] NOT NULL,
    hours                 smallint NOT NULL CHECK (hours BETWEEN 1 AND 40),
    transfer_note         text NOT NULL CHECK (char_length(transfer_note) BETWEEN 1 AND 2000),
    checklist             text[] NOT NULL CHECK (cardinality(checklist) BETWEEN 2 AND 5),
    created_at            timestamptz NOT NULL DEFAULT now(),
    CHECK (cardinality(prerequisite_ids) = cardinality(prerequisite_names)
       AND cardinality(prerequisite_ids) = cardinality(prerequisite_reasons))
);
CREATE INDEX user_custom_skill_drafts_user ON user_custom_skill_drafts (user_id, created_at);

ALTER TABLE user_gap_items
    ADD COLUMN user_custom_skill_draft_id uuid
        REFERENCES user_custom_skill_drafts (id) ON DELETE SET NULL;
