-- A case study's text rewritten in the workshop: the next import keeps it
-- unless asked to replace it.
ALTER TABLE case_study_translations
    ADD COLUMN rewritten BOOLEAN NOT NULL DEFAULT FALSE;
