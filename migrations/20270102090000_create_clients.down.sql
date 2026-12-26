DROP TABLE contact_requests;
DROP TABLE organisation_members;
DROP TABLE organisations;

DELETE FROM login_links WHERE purpose IN ('client-sign-in', 'client-invitation');
ALTER TABLE login_links DROP CONSTRAINT login_links_purpose_check;
ALTER TABLE login_links ADD CONSTRAINT login_links_purpose_check
    CHECK (purpose IN ('enrol-passkey', 'sign-in', 'invitation'));

DELETE FROM account_grants WHERE grant_name = 'client';
ALTER TABLE account_grants DROP CONSTRAINT account_grants_grant_name_check;
ALTER TABLE account_grants ADD CONSTRAINT account_grants_grant_name_check
    CHECK (grant_name IN ('owner', 'recruiter'));
