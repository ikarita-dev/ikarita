CREATE TABLE books (id bigint PRIMARY KEY, title text NOT NULL);
CREATE TABLE IF NOT EXISTS members (id bigint PRIMARY KEY, name text NOT NULL);
CREATE TABLE loans (id bigint PRIMARY KEY, member_id bigint, book_id bigint, returned_at timestamptz);
CREATE TABLE fines_new (loan_id bigint);
CREATE TABLE notices (member_id bigint, body text);
CREATE TABLE visits (day date, total bigint);
