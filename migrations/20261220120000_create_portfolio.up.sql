-- Case studies of the owner's projects and the technologies they use. Each
-- case study reads in every language of the site; its body is a document of
-- blocks (JSON with its format number), its visual and drawings are SVG.

CREATE TABLE technologies (
    technology_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    name text NOT NULL CHECK (name <> ''),
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE case_studies (
    case_study_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    kind text NOT NULL CHECK (kind IN ('personal', 'client', 'employer')),
    -- The first day of the month the project started, and ended (if it did).
    started date NOT NULL CHECK (extract(day FROM started) = 1),
    ended date CHECK (extract(day FROM ended) = 1 AND ended >= started),
    team_size smallint NOT NULL CHECK (team_size > 0),
    -- A draft is only shown to the owner.
    published boolean NOT NULL,
    visual text NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE case_study_translations (
    case_study_id uuid NOT NULL REFERENCES case_studies ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL,
    tagline text NOT NULL,
    role text NOT NULL,
    visual_alt text NOT NULL,
    figures jsonb NOT NULL,
    body jsonb NOT NULL,
    PRIMARY KEY (case_study_id, language)
);

CREATE TABLE case_study_technologies (
    case_study_id uuid NOT NULL REFERENCES case_studies ON DELETE CASCADE,
    technology_id uuid NOT NULL REFERENCES technologies ON DELETE RESTRICT,
    main boolean NOT NULL,
    position smallint NOT NULL,
    PRIMARY KEY (case_study_id, technology_id)
);

CREATE INDEX case_study_technologies_technology_idx ON case_study_technologies (technology_id);

CREATE TABLE case_study_diagrams (
    case_study_id uuid NOT NULL REFERENCES case_studies ON DELETE CASCADE,
    name text NOT NULL,
    svg text NOT NULL,
    PRIMARY KEY (case_study_id, name)
);
