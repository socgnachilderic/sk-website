DELETE FROM comments WHERE target_kind = 'testimonial';
ALTER TABLE comments DROP CONSTRAINT comments_target_kind_check;
ALTER TABLE comments ADD CONSTRAINT comments_target_kind_check CHECK (target_kind IN ('article'));
ALTER TABLE case_studies DROP COLUMN client_project;
DROP TABLE client_story_agreements;
DROP TABLE client_feedback;
