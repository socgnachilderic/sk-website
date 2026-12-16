-- The users become accounts, and the superuser flag the owner grant. Then
-- what gives access to an account: passkeys, recovery codes, sign-in links
-- and sessions. Secrets are stored as their SHA-256 only.
ALTER TABLE users RENAME TO accounts;
ALTER TABLE accounts RENAME COLUMN user_id TO account_id;
ALTER TABLE accounts RENAME CONSTRAINT users_pkey TO accounts_pkey;
ALTER TABLE accounts RENAME CONSTRAINT users_email_key TO accounts_email_key;
ALTER TABLE accounts RENAME CONSTRAINT users_phone_number_key TO accounts_phone_number_key;
ALTER TABLE accounts
    ADD COLUMN language text NOT NULL DEFAULT 'fr' CHECK (language IN ('fr', 'en')),
    ADD COLUMN created_at timestamptz NOT NULL DEFAULT now();

CREATE TABLE account_grants (
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    grant_name text NOT NULL CHECK (grant_name IN ('owner')),
    granted_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (account_id, grant_name)
);
-- One owner at most.
CREATE UNIQUE INDEX account_grants_single_owner ON account_grants (grant_name)
    WHERE grant_name = 'owner';

INSERT INTO account_grants (account_id, grant_name)
    SELECT account_id, 'owner' FROM accounts WHERE is_superuser;
ALTER TABLE accounts DROP COLUMN is_superuser;

CREATE TABLE passkeys (
    passkey_id uuid PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    credential_id bytea NOT NULL UNIQUE,
    name text NOT NULL,
    -- Public key and counters, as written by the WebAuthn library.
    credential jsonb NOT NULL,
    created_at timestamptz NOT NULL,
    last_used_at timestamptz
);
CREATE INDEX passkeys_account ON passkeys (account_id);

CREATE TABLE recovery_codes (
    code_hash bytea PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    created_at timestamptz NOT NULL,
    used_at timestamptz
);
CREATE INDEX recovery_codes_account ON recovery_codes (account_id);

CREATE TABLE login_links (
    token_hash bytea PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    purpose text NOT NULL CHECK (purpose IN ('enrol-passkey')),
    created_at timestamptz NOT NULL DEFAULT now(),
    expires_at timestamptz NOT NULL,
    used_at timestamptz
);

CREATE TABLE sessions (
    token_hash bytea PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    created_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL
);
CREATE INDEX sessions_expiry ON sessions (expires_at);
