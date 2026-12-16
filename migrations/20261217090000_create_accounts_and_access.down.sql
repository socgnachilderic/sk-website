DROP TABLE sessions;
DROP TABLE login_links;
DROP TABLE recovery_codes;
DROP TABLE passkeys;

ALTER TABLE accounts ADD COLUMN is_superuser BOOLEAN NOT NULL DEFAULT FALSE;
UPDATE accounts SET is_superuser = TRUE
    WHERE account_id IN (SELECT account_id FROM account_grants WHERE grant_name = 'owner');
DROP TABLE account_grants;

ALTER TABLE accounts DROP COLUMN created_at, DROP COLUMN language;
ALTER TABLE accounts RENAME CONSTRAINT accounts_phone_number_key TO users_phone_number_key;
ALTER TABLE accounts RENAME CONSTRAINT accounts_email_key TO users_email_key;
ALTER TABLE accounts RENAME CONSTRAINT accounts_pkey TO users_pkey;
ALTER TABLE accounts RENAME COLUMN account_id TO user_id;
ALTER TABLE accounts RENAME TO users;
