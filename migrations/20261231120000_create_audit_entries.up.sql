-- The journal of the owner's changes: who changed what, and when. A line
-- keeps the name its subject bore, so it still reads once the subject is
-- gone; no key ties it to an account or to content, for the same reason.

CREATE TABLE audit_entries (
    entry_id     bigint GENERATED ALWAYS AS IDENTITY PRIMARY KEY,
    occurred_at  timestamptz NOT NULL,
    -- None for the site itself (the trash emptied on time).
    actor_id     uuid,
    action       text NOT NULL CHECK (action <> ''),
    subject_kind text NOT NULL CHECK (subject_kind <> ''),
    subject_id   text NOT NULL,
    label        text NOT NULL
);

CREATE INDEX audit_entries_latest ON audit_entries (occurred_at DESC, entry_id DESC);
CREATE INDEX audit_entries_subject ON audit_entries (subject_kind, subject_id, occurred_at DESC);
