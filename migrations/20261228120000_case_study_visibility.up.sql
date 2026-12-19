-- Who may read a case study: everyone, the recruiters, or the owner alone (a
-- draft). It replaces the published flag; drafts stay private.

ALTER TABLE case_studies
    ADD COLUMN visibility text NOT NULL DEFAULT 'public'
        CHECK (visibility IN ('public', 'restricted', 'private'));

UPDATE case_studies SET visibility = 'private' WHERE NOT published;

ALTER TABLE case_studies ALTER COLUMN visibility DROP DEFAULT;
ALTER TABLE case_studies DROP COLUMN published;
