-- The sorts of seeds in the drawers.
CREATE TABLE seeds (
    id BIGINT PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE TABLE loans (
    id BIGINT PRIMARY KEY,
    seed_id BIGINT NOT NULL REFERENCES seeds (id),
    person TEXT NOT NULL
);
