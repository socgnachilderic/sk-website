-- Members: anyone with an address they prove is theirs. An account holds the
-- name it appears under, and names and addresses of any usual length.
ALTER TABLE accounts
    ADD COLUMN display_name text CHECK (display_name <> ''),
    ALTER COLUMN first_name TYPE text,
    ALTER COLUMN last_name TYPE text,
    ALTER COLUMN email TYPE text;

-- Someone about to become a member: no account exists until they finish.
-- What GitHub or Google said of them waits here too.
CREATE TABLE sign_ups (
    token_hash bytea PRIMARY KEY,
    email text NOT NULL,
    first_name text,
    last_name text,
    provider text,
    subject text,
    username text,
    language text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    used_at timestamptz,
    CHECK ((provider IS NULL) = (subject IS NULL) AND (provider IS NULL) = (username IS NULL))
);
CREATE INDEX sign_ups_email ON sign_ups (email, created_at);
CREATE INDEX sign_ups_expiry ON sign_ups (expires_at);
