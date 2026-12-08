-- A session belongs to the browser that holds its secret key; only the key's hash is stored.
-- Sessions from before have no key, so nobody could use them; the profiles from before stay
-- stored, but belong to no browser.
DELETE FROM sessions;
ALTER TABLE sessions ADD COLUMN token_hash bytea NOT NULL CHECK (octet_length(token_hash) = 32);
CREATE UNIQUE INDEX sessions_one_open_per_browser ON sessions (token_hash) WHERE ended_at IS NULL;
CREATE INDEX sessions_token ON sessions (token_hash, user_id);
