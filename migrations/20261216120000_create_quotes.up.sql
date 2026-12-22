-- Quotes kept by the owner: one row per quote, one per language it reads in,
-- and the steps of the home page's journey that each carry one.
CREATE TABLE quotes (
    quote_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    original_language text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE quote_translations (
    quote_id uuid NOT NULL REFERENCES quotes ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    text text NOT NULL,
    author text NOT NULL,
    work text,
    date text,
    translation_note text,
    PRIMARY KEY (quote_id, language)
);

CREATE TABLE journey_quotes (
    step text PRIMARY KEY CHECK (
        step IN ('interface', 'api', 'domain', 'data', 'return', 'long-loop', 'response')
    ),
    quote_id uuid NOT NULL REFERENCES quotes ON DELETE CASCADE
);
