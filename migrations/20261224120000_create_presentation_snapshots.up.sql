-- A presentation as it was sent to recruiters, frozen in a versioned JSON
-- document, and the visits of the recruiters invited to it. Neither is
-- ever changed: snapshots and views are only added.

CREATE TABLE presentation_snapshots (
    snapshot_id uuid PRIMARY KEY,
    presentation_id uuid REFERENCES presentations ON DELETE SET NULL,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    content jsonb NOT NULL,
    sent_at timestamptz NOT NULL
);
CREATE INDEX presentation_snapshots_presentation ON presentation_snapshots (presentation_id);

-- The reader is an account of the identity context, named by its id: no
-- key crosses a context.
CREATE TABLE presentation_views (
    snapshot_id uuid NOT NULL REFERENCES presentation_snapshots ON DELETE CASCADE,
    account_id uuid NOT NULL,
    viewed_at timestamptz NOT NULL
);
CREATE INDEX presentation_views_snapshot ON presentation_views (snapshot_id, viewed_at);
