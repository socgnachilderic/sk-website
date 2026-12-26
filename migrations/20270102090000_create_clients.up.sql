-- What prospects ask for, the organisations the owner works for, and the
-- people who follow the work in their name.

ALTER TABLE account_grants DROP CONSTRAINT account_grants_grant_name_check;
ALTER TABLE account_grants ADD CONSTRAINT account_grants_grant_name_check
    CHECK (grant_name IN ('owner', 'recruiter', 'client'));

ALTER TABLE login_links DROP CONSTRAINT login_links_purpose_check;
ALTER TABLE login_links ADD CONSTRAINT login_links_purpose_check
    CHECK (purpose IN ('enrol-passkey', 'sign-in', 'invitation', 'client-sign-in', 'client-invitation'));

CREATE TABLE organisations (
    organisation_id uuid PRIMARY KEY,
    name text NOT NULL CHECK (name <> ''),
    created_at timestamptz NOT NULL
);

CREATE TABLE organisation_members (
    organisation_id uuid NOT NULL REFERENCES organisations ON DELETE CASCADE,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    first_name text NOT NULL,
    last_name text NOT NULL,
    email text NOT NULL,
    invited_by uuid,
    invited_at timestamptz NOT NULL,
    PRIMARY KEY (organisation_id, account_id)
);
CREATE INDEX organisation_members_account ON organisation_members (account_id);

CREATE TABLE contact_requests (
    request_id uuid PRIMARY KEY,
    first_name text NOT NULL,
    last_name text NOT NULL,
    email text NOT NULL,
    company text,
    need text NOT NULL CHECK (need <> ''),
    language text NOT NULL,
    received_at timestamptz NOT NULL,
    state text NOT NULL CHECK (state IN ('received', 'accepted', 'declined')),
    decided_at timestamptz,
    organisation_id uuid REFERENCES organisations ON DELETE SET NULL,
    CHECK ((state = 'received') = (decided_at IS NULL))
);
CREATE INDEX contact_requests_received ON contact_requests (received_at DESC);
CREATE INDEX contact_requests_email ON contact_requests (lower(email), received_at);
