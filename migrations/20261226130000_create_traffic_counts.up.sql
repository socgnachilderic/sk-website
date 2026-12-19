-- How much the public site is read, without following anyone: one total
-- per day, hour (UTC), page (its path without the language) and source
-- family. No cookie, address, identifier or row per visitor exists.

CREATE TABLE traffic_counts (
    day date NOT NULL,
    hour smallint NOT NULL CHECK (hour BETWEEN 0 AND 23),
    page text NOT NULL CHECK (page ~ '^/[a-z0-9/-]*$'),
    source text NOT NULL CHECK (source IN ('search', 'social', 'direct', 'referral', 'within')),
    views integer NOT NULL CHECK (views > 0),
    PRIMARY KEY (day, hour, page, source)
);
