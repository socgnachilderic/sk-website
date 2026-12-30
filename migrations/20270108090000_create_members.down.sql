DROP TABLE sign_ups;
ALTER TABLE accounts
    DROP COLUMN display_name,
    ALTER COLUMN first_name TYPE varchar(50),
    ALTER COLUMN last_name TYPE varchar(50),
    ALTER COLUMN email TYPE varchar(50);
