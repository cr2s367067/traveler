-- Travel data: written only by the import job (traveler-import).
CREATE TABLE destinations (
  id            TEXT PRIMARY KEY,
  name          TEXT NOT NULL,
  country       TEXT NOT NULL,
  lat           DOUBLE PRECISION NOT NULL,
  lng           DOUBLE PRECISION NOT NULL,
  interests     TEXT[] NOT NULL,
  budget_level  SMALLINT NOT NULL CHECK (budget_level BETWEEN 1 AND 3),
  days_min      SMALLINT NOT NULL,
  days_max      SMALLINT NOT NULL,
  details       JSONB NOT NULL,
  source        TEXT NOT NULL
);

CREATE TABLE origin_defaults (
  origin        TEXT PRIMARY KEY,
  language      TEXT NOT NULL,
  days          SMALLINT NOT NULL,
  budget_level  SMALLINT NOT NULL CHECK (budget_level BETWEEN 1 AND 3),
  currency      TEXT NOT NULL,
  likely        TEXT[] NOT NULL
);
