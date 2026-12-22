-- The blog: topics the owner manages, and articles told in one or both
-- languages. Each version keeps the draft being written apart from the text
-- readers get, which publishing copies from the draft.

CREATE TABLE blog_topics (
    slug     text PRIMARY KEY,
    position smallint NOT NULL
);

CREATE TABLE blog_topic_names (
    topic_slug text NOT NULL REFERENCES blog_topics (slug) ON UPDATE CASCADE ON DELETE CASCADE,
    language   text NOT NULL CHECK (language IN ('fr', 'en')),
    name       text NOT NULL,
    PRIMARY KEY (topic_slug, language)
);

CREATE TABLE blog_articles (
    article_id uuid PRIMARY KEY,
    featured   boolean NOT NULL,
    created_at timestamptz NOT NULL
);

CREATE TABLE blog_article_topics (
    article_id uuid NOT NULL REFERENCES blog_articles (article_id) ON DELETE CASCADE,
    topic_slug text NOT NULL REFERENCES blog_topics (slug) ON UPDATE CASCADE ON DELETE CASCADE,
    position   smallint NOT NULL,
    PRIMARY KEY (article_id, topic_slug)
);

CREATE TABLE blog_versions (
    article_id         uuid NOT NULL REFERENCES blog_articles (article_id) ON DELETE CASCADE,
    language           text NOT NULL CHECK (language IN ('fr', 'en')),
    slug               text NOT NULL,
    title              text NOT NULL,
    summary            text NOT NULL,
    body               jsonb NOT NULL,
    written_at         timestamptz NOT NULL,
    published_title    text,
    published_summary  text,
    published_body     jsonb,
    first_published_at timestamptz,
    last_published_at  timestamptz,
    PRIMARY KEY (article_id, language),
    -- An address leads to one article in each language.
    UNIQUE (language, slug),
    CHECK (
        (published_body IS NULL) = (first_published_at IS NULL)
        AND (published_body IS NULL) = (last_published_at IS NULL)
        AND (published_body IS NULL) = (published_title IS NULL)
        AND (published_body IS NULL) = (published_summary IS NULL)
    )
);
