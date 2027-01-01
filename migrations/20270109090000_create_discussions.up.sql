-- What readers write under what the site publishes. What is commented
-- belongs to another context: it is named by its kind and its identifier.
CREATE TABLE comments (
    comment_id uuid PRIMARY KEY,
    target_kind text NOT NULL CHECK (target_kind IN ('article')),
    target_id uuid NOT NULL,
    -- One level deep: an answer names the comment that opened its thread.
    answers uuid REFERENCES comments ON DELETE CASCADE,
    -- No foreign key: the account belongs to the identity context, which
    -- erases it through its own port. Null once its author left.
    author_id uuid,
    author_name text,
    by_owner boolean NOT NULL DEFAULT false,
    -- Null once removed: only the place stays, for the answers.
    text text,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    written_at timestamptz NOT NULL,
    edited_at timestamptz,
    state text NOT NULL CHECK (state IN ('waiting', 'published', 'hidden', 'removed')),
    CHECK ((author_id IS NULL) = (author_name IS NULL)),
    CHECK ((text IS NULL) = (state = 'removed'))
);
CREATE INDEX comments_target ON comments (target_kind, target_id, written_at);
CREATE INDEX comments_author ON comments (author_id, written_at);
CREATE INDEX comments_answers ON comments (answers);

-- How an account stands: nothing is kept about a newcomer.
CREATE TABLE commenters (
    account_id uuid PRIMARY KEY,
    trusted_at timestamptz,
    blocked_at timestamptz,
    refuses_news boolean NOT NULL DEFAULT false
);

-- Comments readers pointed out, until the owner decides.
CREATE TABLE comment_reports (
    report_id bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    comment_id uuid NOT NULL REFERENCES comments ON DELETE CASCADE,
    -- Null for a visitor.
    reporter_id uuid,
    reason text NOT NULL DEFAULT '',
    reported_at timestamptz NOT NULL,
    UNIQUE (comment_id, reporter_id)
);
