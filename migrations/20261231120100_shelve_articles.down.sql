DROP INDEX blog_articles_trashed;

ALTER TABLE blog_articles
    DROP COLUMN archived_at,
    DROP COLUMN trashed_at;
