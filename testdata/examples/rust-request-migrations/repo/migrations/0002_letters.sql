CREATE TABLE letters (
    id BIGINT PRIMARY KEY,
    loan_id BIGINT NOT NULL REFERENCES loans (id)
);

ALTER TABLE seeds ADD COLUMN sown_in TEXT;
