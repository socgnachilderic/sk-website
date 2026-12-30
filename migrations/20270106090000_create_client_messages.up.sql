-- The thread of each project done for a client, and how far everyone follows
-- it.

ALTER TABLE client_project_events DROP CONSTRAINT client_project_events_kind_check;
ALTER TABLE client_project_events ADD CONSTRAINT client_project_events_kind_check
    CHECK (kind IN ('opened', 'started', 'submitted', 'changes_asked', 'approved', 'stopped',
        'resumed', 'reviewed', 'renamed'));
CREATE INDEX client_project_events_occurred ON client_project_events (occurred_at);

CREATE TABLE client_messages (
    message_id uuid PRIMARY KEY,
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    sent_at timestamptz NOT NULL,
    -- Who among the client's people, with the name they had then; the owner
    -- when there is none.
    client_id uuid,
    client_name text,
    text text NOT NULL CHECK (text <> ''),
    CHECK ((client_id IS NULL) = (client_name IS NULL))
);
CREATE INDEX client_messages_thread ON client_messages (project_id, sent_at);
CREATE INDEX client_messages_sent ON client_messages (sent_at);

-- Up to when someone read the thread of a project, and was told by email of
-- what happened on it.
CREATE TABLE client_project_followers (
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    read_until timestamptz,
    told_until timestamptz,
    PRIMARY KEY (project_id, account_id)
);

-- What someone chose not to be told of by email: nothing until they choose.
CREATE TABLE client_news_refused (
    account_id uuid NOT NULL REFERENCES accounts ON DELETE CASCADE,
    topic text NOT NULL,
    PRIMARY KEY (account_id, topic)
);
