-- A finished path no longer changes, so no skill is added after its capstone.
ALTER TABLE user_gap_items DROP COLUMN after_capstone;
