CREATE EXTENSION IF NOT EXISTS pgcrypto;   -- gen_random_uuid()

CREATE TABLE plans (
  id              UUID PRIMARY KEY DEFAULT gen_random_uuid(),
  schema_version  INT  NOT NULL,
  title           TEXT NOT NULL,             -- copied out of data for listing
  origin          TEXT NOT NULL,
  start_date      DATE,
  end_date        DATE,
  data            JSONB NOT NULL,            -- full validated plan input
  created_at      TIMESTAMPTZ NOT NULL DEFAULT now(),
  updated_at      TIMESTAMPTZ NOT NULL DEFAULT now()
);
-- Keyset paging for list_plans and GET /plans: newest update first.
CREATE INDEX plans_updated_idx ON plans (updated_at DESC, id DESC);
