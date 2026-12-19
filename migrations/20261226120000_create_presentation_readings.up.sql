-- What each recruiter read in a presentation sent to them: seconds spent
-- and projects opened, totalled per reader and spot (the hook, the profile
-- or a part by its position). No trace of the scrolling itself is kept.

CREATE TABLE presentation_readings (
    snapshot_id uuid NOT NULL REFERENCES presentation_snapshots ON DELETE CASCADE,
    account_id uuid NOT NULL,
    spot text NOT NULL CHECK (spot ~ '^(hook|profile|section-[0-9]+)$'),
    seconds integer NOT NULL DEFAULT 0 CHECK (seconds >= 0),
    opens integer NOT NULL DEFAULT 0 CHECK (opens >= 0),
    last_at timestamptz NOT NULL,
    PRIMARY KEY (snapshot_id, account_id, spot)
);
