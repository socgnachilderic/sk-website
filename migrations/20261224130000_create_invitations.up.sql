-- Recruiters: accounts the owner invites, known by name and email alone,
-- who sign in with a link sent by email (or a passkey); the owner's
-- invitations to read a presentation as it was sent, for a while.

ALTER TABLE accounts
    ALTER COLUMN jobs DROP NOT NULL,
    ALTER COLUMN birthdate DROP NOT NULL,
    ALTER COLUMN country DROP NOT NULL,
    ALTER COLUMN city DROP NOT NULL;

ALTER TABLE account_grants DROP CONSTRAINT account_grants_grant_name_check;
ALTER TABLE account_grants ADD CONSTRAINT account_grants_grant_name_check
    CHECK (grant_name IN ('owner', 'recruiter'));

ALTER TABLE login_links DROP CONSTRAINT login_links_purpose_check;
ALTER TABLE login_links ADD CONSTRAINT login_links_purpose_check
    CHECK (purpose IN ('enrol-passkey', 'sign-in', 'invitation'));
-- Where a link leads: the presentation an invitation opens.
ALTER TABLE login_links ADD COLUMN target uuid;
CREATE INDEX login_links_account ON login_links (account_id, purpose, created_at);

-- The resource is a presentation as it was sent, of the resume context,
-- named by its id: no key crosses a context.
CREATE TABLE invitations (
    invitation_id uuid PRIMARY KEY,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    resource_id uuid NOT NULL,
    label text NOT NULL CHECK (label <> ''),
    company text,
    created_at timestamptz NOT NULL,
    expires_at timestamptz NOT NULL,
    opened_at timestamptz,
    revoked_at timestamptz
);
CREATE INDEX invitations_account ON invitations (account_id, resource_id);
