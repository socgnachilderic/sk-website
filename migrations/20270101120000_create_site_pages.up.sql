-- What the owner writes of the site's own pages: the lines of the home and
-- method pages that replace those written in the code (one row per spot and
-- language), and the pages told as documents, shown once published.
CREATE TABLE copy_lines (
    spot text NOT NULL CHECK (spot <> ''),
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    text text NOT NULL CHECK (text <> ''),
    updated_at timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (spot, language)
);

CREATE TABLE site_pages (
    name text PRIMARY KEY CHECK (name IN ('about', 'services')),
    published boolean NOT NULL DEFAULT false,
    updated_at timestamptz NOT NULL DEFAULT now()
);

CREATE TABLE site_page_texts (
    name text NOT NULL REFERENCES site_pages ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    lede text,
    body jsonb NOT NULL,
    PRIMARY KEY (name, language)
);
