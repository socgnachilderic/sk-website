-- The presentations the owner prepares for an application: a title, a hook,
-- a language, and the catalogue items and projects chosen, in their order,
-- each told as catalogued, from one of its angles or in words of its own.
-- Items and projects are named by slug: no key crosses a context.

CREATE TABLE presentations (
    presentation_id uuid PRIMARY KEY,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    hook text,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE presentation_selections (
    presentation_id uuid NOT NULL REFERENCES presentations ON DELETE CASCADE,
    position smallint NOT NULL,
    subject text NOT NULL CHECK (subject IN ('item', 'project')),
    slug text NOT NULL,
    angle text,
    own_text text CHECK (own_text <> ''),
    PRIMARY KEY (presentation_id, position),
    UNIQUE (presentation_id, subject, slug),
    CHECK (angle IS NULL OR own_text IS NULL),
    CHECK (angle IS NULL OR subject = 'item')
);
