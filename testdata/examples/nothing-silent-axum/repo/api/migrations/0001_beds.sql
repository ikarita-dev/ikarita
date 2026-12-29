CREATE TABLE beds (
    id BIGSERIAL PRIMARY KEY,
    name TEXT NOT NULL
);

CREATE VIEW open_beds AS SELECT id, name FROM beds;
