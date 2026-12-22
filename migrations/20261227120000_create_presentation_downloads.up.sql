-- Each time an invited recruiter downloads a presentation sent to them as a
-- PDF. Like the visits, downloads are only ever added.

CREATE TABLE presentation_downloads (
    snapshot_id uuid NOT NULL REFERENCES presentation_snapshots ON DELETE CASCADE,
    account_id uuid NOT NULL,
    downloaded_at timestamptz NOT NULL
);

CREATE INDEX presentation_downloads_snapshot ON presentation_downloads (snapshot_id, downloaded_at DESC);
