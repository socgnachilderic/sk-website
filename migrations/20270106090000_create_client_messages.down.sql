DROP TABLE client_news_refused;
DROP TABLE client_project_followers;
DROP TABLE client_messages;
DROP INDEX client_project_events_occurred;
DELETE FROM client_project_events WHERE kind = 'renamed';
ALTER TABLE client_project_events DROP CONSTRAINT client_project_events_kind_check;
ALTER TABLE client_project_events ADD CONSTRAINT client_project_events_kind_check
    CHECK (kind IN ('opened', 'started', 'submitted', 'changes_asked', 'approved', 'stopped',
        'resumed', 'reviewed'));
