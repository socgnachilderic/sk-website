-- An article may be archived (off the site, kept out of the way) or sent to
-- the trash, which deletes it for good thirty days later. In the trash it
-- keeps whether it was archived, so restoring puts it back where it was.

ALTER TABLE blog_articles
    ADD COLUMN archived_at timestamptz,
    ADD COLUMN trashed_at  timestamptz;

CREATE INDEX blog_articles_trashed ON blog_articles (trashed_at) WHERE trashed_at IS NOT NULL;
