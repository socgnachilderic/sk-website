-- Failed sign-ins, counted per identifier typed and per address, to slow
-- down whoever keeps guessing. Keys are SHA-256 hashes: an identifier nobody
-- owns is never stored in clear. A count older than a day starts over.
CREATE TABLE sign_in_failures (
    attempter_hash BYTEA PRIMARY KEY CHECK (octet_length(attempter_hash) = 32),
    failures INTEGER NOT NULL CHECK (failures > 0),
    last_failed_at TIMESTAMPTZ NOT NULL
);

CREATE INDEX sign_in_failures_last_failed_at_idx ON sign_in_failures (last_failed_at);
