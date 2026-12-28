-- The owner's board for each project: tasks in columns, in order. A change
-- rewrites the board under a new revision, so two windows cannot overwrite
-- one another.

ALTER TABLE client_projects ADD COLUMN board_revision integer NOT NULL DEFAULT 0;

CREATE TABLE client_tasks (
    task_id uuid PRIMARY KEY,
    project_id uuid NOT NULL REFERENCES client_projects ON DELETE CASCADE,
    board_column text NOT NULL CHECK (board_column IN ('todo', 'doing', 'checking', 'done')),
    position integer NOT NULL,
    title text NOT NULL CHECK (title <> ''),
    note text,
    UNIQUE (project_id, board_column, position)
);
