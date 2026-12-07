-- Skills the plan catalog needs (D16): languages and frameworks skills.json lacks (source stack:
-- Rust, Axum) and plan steps (source plan: "Cargo", capstones), each with a stable UUID v5.
-- A plan skill keeps the plan's category, since it has no parent to take one from.
ALTER TABLE skills DROP CONSTRAINT skills_source_check;
ALTER TABLE skills ADD CONSTRAINT skills_source_check
    CHECK (source IN ('graph', 'custom', 'stack', 'plan'));
ALTER TABLE skills ADD COLUMN category text CHECK (char_length(category) <= 40);
