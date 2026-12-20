-- What the search port finds, until a dedicated engine takes over: one row
-- per document of an index, searched by trigrams on its folded text.

CREATE EXTENSION IF NOT EXISTS pg_trgm;

CREATE TABLE search_documents (
    index_name text NOT NULL,
    document_id text NOT NULL,
    title text NOT NULL,
    subtitle text,
    -- The title and every term, lowercase and without accents.
    search_text text NOT NULL,
    visibility text NOT NULL CHECK (visibility IN ('public', 'restricted', 'private')),
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (index_name, document_id)
);

CREATE INDEX search_documents_text ON search_documents USING gin (search_text gin_trgm_ops);
