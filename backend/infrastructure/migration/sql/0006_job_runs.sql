-- The last period each timed job finished, so one server does it and a missed one is caught up.
CREATE TABLE job_runs (
    name text PRIMARY KEY,
    ran_for timestamptz NOT NULL
);
