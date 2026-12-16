-- The gazetteer behind the city field of a profile: GeoNames' cities of
-- 5,000 people or more, replaced as a whole by `sk-cli import-cities`.
CREATE TABLE cities (
    geoname_id INTEGER PRIMARY KEY,
    country CHAR(2) NOT NULL,
    name TEXT NOT NULL,
    -- Lowercase, without accents: what a search matches the start of.
    search_key TEXT NOT NULL,
    region TEXT,
    population INTEGER NOT NULL CHECK (population >= 0)
);

CREATE INDEX cities_search ON cities (country, search_key text_pattern_ops);
