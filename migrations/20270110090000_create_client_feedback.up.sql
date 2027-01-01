-- What a client says about the collaboration, and what they agreed to show
-- of it. Nothing is published without the agreement recorded beside it.
CREATE TABLE client_feedback (
    feedback_id uuid PRIMARY KEY,
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    author_id uuid NOT NULL,
    author_name text NOT NULL,
    text text NOT NULL,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    written_at timestamptz NOT NULL,
    -- When its author agreed to this very text being published, and the
    -- organisation they let appear beside their name.
    agreed_at timestamptz,
    shown_organisation text,
    published_at timestamptz,
    UNIQUE (project_id, author_id),
    CHECK (published_at IS NULL OR agreed_at IS NOT NULL),
    CHECK (shown_organisation IS NULL OR agreed_at IS NOT NULL)
);
CREATE INDEX client_feedback_published ON client_feedback (published_at) WHERE published_at IS NOT NULL;

-- Whether the client lets their project be told as a case study, and the
-- words they want kept out of it.
CREATE TABLE client_story_agreements (
    project_id uuid PRIMARY KEY REFERENCES client_projects ON DELETE CASCADE,
    asked_at timestamptz NOT NULL,
    agreed boolean,
    answered_at timestamptz,
    client_id uuid,
    client_name text,
    kept_private text[] NOT NULL DEFAULT '{}',
    CHECK ((agreed IS NULL) = (answered_at IS NULL)),
    CHECK ((client_id IS NULL) = (client_name IS NULL))
);

-- The client's project a case study tells: readable by others only while
-- the client agrees. No foreign key across contexts.
ALTER TABLE case_studies ADD COLUMN client_project uuid;

ALTER TABLE comments DROP CONSTRAINT comments_target_kind_check;
ALTER TABLE comments ADD CONSTRAINT comments_target_kind_check
    CHECK (target_kind IN ('article', 'testimonial'));
