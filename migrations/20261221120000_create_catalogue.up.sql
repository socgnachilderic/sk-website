-- The owner's professional profile and the catalogue of their career:
-- experiences, education, skills and certifications, each entered once, in
-- every language of the site, and told from several angles.

CREATE TABLE owner_profile_texts (
    language text PRIMARY KEY CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    tagline text NOT NULL CHECK (tagline <> ''),
    summary text NOT NULL CHECK (summary <> ''),
    location text,
    highlights text[] NOT NULL DEFAULT '{}',
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE skill_groups (
    skill_group_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    position smallint NOT NULL
);

CREATE TABLE skill_group_names (
    skill_group_id uuid NOT NULL REFERENCES skill_groups ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    name text NOT NULL CHECK (name <> ''),
    PRIMARY KEY (skill_group_id, language)
);

CREATE TABLE catalogue_items (
    catalogue_item_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    kind text NOT NULL CHECK (kind IN ('experience', 'education', 'skill', 'certification')),
    organisation text,
    -- The first day of the month it started, and ended (if it did).
    started date CHECK (extract(day FROM started) = 1),
    ended date CHECK (extract(day FROM ended) = 1 AND ended >= started),
    skill_group_id uuid REFERENCES skill_groups ON DELETE RESTRICT,
    link text,
    position smallint NOT NULL,
    created_at timestamptz NOT NULL DEFAULT now(),
    updated_at timestamptz NOT NULL DEFAULT now(),
    CHECK ((kind = 'skill') = (skill_group_id IS NOT NULL)),
    CHECK ((kind = 'skill') = (started IS NULL))
);

CREATE TABLE catalogue_item_texts (
    catalogue_item_id uuid NOT NULL REFERENCES catalogue_items ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    subtitle text,
    place text,
    summary text,
    highlights text[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (catalogue_item_id, language)
);

-- Technologies by the slug of the portfolio's: the two contexts stay apart.
CREATE TABLE catalogue_item_technologies (
    catalogue_item_id uuid NOT NULL REFERENCES catalogue_items ON DELETE CASCADE,
    technology text NOT NULL,
    position smallint NOT NULL,
    PRIMARY KEY (catalogue_item_id, technology)
);

CREATE TABLE catalogue_angle_texts (
    catalogue_item_id uuid NOT NULL REFERENCES catalogue_items ON DELETE CASCADE,
    angle text NOT NULL,
    position smallint NOT NULL,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    summary text,
    highlights text[] NOT NULL DEFAULT '{}',
    PRIMARY KEY (catalogue_item_id, angle, language)
);
