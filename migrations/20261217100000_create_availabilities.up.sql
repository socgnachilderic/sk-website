-- The owner's availability for a new position and for a mission, dated.
CREATE TABLE availabilities (
    kind text PRIMARY KEY CHECK (kind IN ('position', 'mission')),
    status text NOT NULL CHECK (status IN ('available', 'listening', 'unavailable')),
    updated_at timestamptz NOT NULL
);
