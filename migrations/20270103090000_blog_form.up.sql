-- A piece of writing is an article to read or a workshop to do: the same
-- text, topics and publication, listed apart.

ALTER TABLE blog_articles
    ADD COLUMN form text NOT NULL DEFAULT 'article' CHECK (form IN ('article', 'workshop'));
