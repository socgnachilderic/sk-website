ALTER TABLE case_studies ADD COLUMN published boolean NOT NULL DEFAULT false;

UPDATE case_studies SET published = visibility = 'public';

ALTER TABLE case_studies ALTER COLUMN published DROP DEFAULT;
ALTER TABLE case_studies DROP COLUMN visibility;
