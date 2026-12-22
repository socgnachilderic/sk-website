DROP TABLE invitations;
DROP INDEX login_links_account;
ALTER TABLE login_links DROP COLUMN target;
DELETE FROM login_links WHERE purpose <> 'enrol-passkey';
ALTER TABLE login_links DROP CONSTRAINT login_links_purpose_check;
ALTER TABLE login_links ADD CONSTRAINT login_links_purpose_check
    CHECK (purpose IN ('enrol-passkey'));
DELETE FROM accounts a WHERE EXISTS (
    SELECT 1 FROM account_grants g
    WHERE g.account_id = a.account_id AND g.grant_name = 'recruiter'
) AND NOT EXISTS (
    SELECT 1 FROM account_grants g
    WHERE g.account_id = a.account_id AND g.grant_name = 'owner'
);
DELETE FROM account_grants WHERE grant_name = 'recruiter';
ALTER TABLE account_grants DROP CONSTRAINT account_grants_grant_name_check;
ALTER TABLE account_grants ADD CONSTRAINT account_grants_grant_name_check
    CHECK (grant_name IN ('owner'));
ALTER TABLE accounts
    ALTER COLUMN jobs SET NOT NULL,
    ALTER COLUMN birthdate SET NOT NULL,
    ALTER COLUMN country SET NOT NULL,
    ALTER COLUMN city SET NOT NULL;
