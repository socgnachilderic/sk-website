-- An account's identity at an outside identity provider (Casdoor today):
-- the provider checks passwords and codes first, the site keeps a copy of the
-- last password that worked to take over when the provider cannot be reached.
CREATE TABLE provider_links (
    account_id UUID NOT NULL REFERENCES accounts (account_id) ON DELETE CASCADE,
    provider TEXT NOT NULL,
    subject TEXT NOT NULL,
    username TEXT NOT NULL,
    linked_at TIMESTAMPTZ NOT NULL,
    PRIMARY KEY (account_id, provider),
    UNIQUE (provider, subject)
);
