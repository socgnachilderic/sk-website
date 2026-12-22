-- The owner's reading notebook (each book with the quote kept from it) and
-- the publications of their social networks put forward on the home page,
-- as links out.

CREATE TABLE books (
    book_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    quote_id uuid NOT NULL REFERENCES quotes ON DELETE RESTRICT,
    finished smallint CHECK (finished BETWEEN 1000 AND 9999),
    position smallint NOT NULL
);

CREATE TABLE book_texts (
    book_id uuid NOT NULL REFERENCES books ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    author text NOT NULL CHECK (author <> ''),
    note text,
    PRIMARY KEY (book_id, language)
);

CREATE TABLE notable_posts (
    notable_post_id uuid PRIMARY KEY DEFAULT gen_random_uuid(),
    slug text NOT NULL UNIQUE,
    network text NOT NULL
        CHECK (network IN ('linkedin', 'github', 'x', 'mastodon', 'youtube', 'blog')),
    url text NOT NULL CHECK (url LIKE 'https://%'),
    -- The first day of the month it was published.
    published date NOT NULL CHECK (extract(day FROM published) = 1),
    position smallint NOT NULL
);

CREATE TABLE notable_post_texts (
    notable_post_id uuid NOT NULL REFERENCES notable_posts ON DELETE CASCADE,
    language text NOT NULL CHECK (language IN ('fr', 'en')),
    title text NOT NULL CHECK (title <> ''),
    excerpt text NOT NULL CHECK (excerpt <> ''),
    PRIMARY KEY (notable_post_id, language)
);
