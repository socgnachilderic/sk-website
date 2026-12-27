-- The projects done for the organisations. A project is its history: one
-- line per decision, never changed nor removed on its own; where the project
-- stands is read from those lines.

CREATE TABLE client_projects (
    project_id uuid PRIMARY KEY,
    organisation_id uuid NOT NULL REFERENCES organisations ON DELETE CASCADE,
    name text NOT NULL CHECK (name <> ''),
    summary text
);
CREATE INDEX client_projects_organisation ON client_projects (organisation_id);

CREATE TABLE client_project_events (
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    -- The place in the history, from 0: two decisions made at once cannot
    -- take the same one.
    position integer NOT NULL CHECK (position >= 0),
    occurred_at timestamptz NOT NULL,
    -- Who among the client's people, with the name they had then; the owner
    -- when there is none.
    client_id uuid,
    client_name text,
    kind text NOT NULL CHECK (kind IN ('opened', 'started', 'submitted', 'changes_asked',
        'approved', 'stopped', 'resumed', 'reviewed')),
    phase text,
    note text,
    -- The deliverables handed over: [{"title": …, "link": …}].
    deliverables jsonb,
    PRIMARY KEY (project_id, position),
    CHECK ((client_id IS NULL) = (client_name IS NULL)),
    CHECK ((kind = 'started') = (phase IS NOT NULL)),
    CHECK ((kind = 'submitted') = (deliverables IS NOT NULL))
);
