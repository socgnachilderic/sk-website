-- The documents of the projects done for clients, with every version. Their
-- files are in the object store, under `clients/`.

CREATE TABLE client_documents (
    document_id uuid PRIMARY KEY,
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    name text NOT NULL CHECK (name <> '')
);
-- Handed over under a name already there, a file is a new version of it.
CREATE UNIQUE INDEX client_documents_name ON client_documents (project_id, lower(name));

CREATE TABLE client_document_versions (
    document_id uuid NOT NULL REFERENCES client_documents ON DELETE CASCADE,
    number integer NOT NULL CHECK (number > 0),
    -- Names the file in the store.
    file_id uuid NOT NULL UNIQUE,
    deposited_at timestamptz NOT NULL,
    -- Who among the client's people, with the name they had then; the owner
    -- when there is none.
    client_id uuid,
    client_name text,
    format text NOT NULL,
    size bigint NOT NULL CHECK (size > 0),
    PRIMARY KEY (document_id, number),
    CHECK ((client_id IS NULL) = (client_name IS NULL))
);
CREATE INDEX client_document_versions_deposited ON client_document_versions (deposited_at);
