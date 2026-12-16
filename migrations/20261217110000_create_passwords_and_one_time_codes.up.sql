-- Signing in with an email address or a phone number, and a password or a
-- one-time code sent by email or text message.

-- At most one password per account, kept as its Argon2 hash (PHC string).
CREATE TABLE passwords (
    account_id UUID PRIMARY KEY REFERENCES accounts (account_id) ON DELETE CASCADE,
    password_hash TEXT NOT NULL,
    updated_at TIMESTAMPTZ NOT NULL
);

-- Only the latest code of an account is kept: asking for a new one replaces it.
CREATE TABLE one_time_codes (
    code_id UUID PRIMARY KEY,
    account_id UUID NOT NULL UNIQUE REFERENCES accounts (account_id) ON DELETE CASCADE,
    channel TEXT NOT NULL CHECK (channel IN ('email', 'phone')),
    code_hash BYTEA NOT NULL,
    created_at TIMESTAMPTZ NOT NULL,
    attempts SMALLINT NOT NULL DEFAULT 0 CHECK (attempts >= 0),
    used_at TIMESTAMPTZ
);

-- A phone number is looked up by its digits alone, however it was typed.
CREATE INDEX accounts_phone_digits_idx
    ON accounts ((regexp_replace(phone_number, '[^0-9]', '', 'g')));
