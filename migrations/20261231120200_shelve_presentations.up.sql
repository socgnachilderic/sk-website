-- A presentation may be archived once its application is over, or sent to
-- the trash, which deletes it for good thirty days later. What was sent from
-- it stays readable either way (presentation_snapshots).

ALTER TABLE presentations
    ADD COLUMN archived_at timestamptz,
    ADD COLUMN trashed_at  timestamptz;
