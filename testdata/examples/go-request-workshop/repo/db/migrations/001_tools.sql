-- +goose Up
CREATE TABLE tools (id INTEGER PRIMARY KEY, name TEXT);
CREATE TABLE loans (id INTEGER PRIMARY KEY, tool_id INTEGER, member_id INTEGER);
CREATE TABLE members (id INTEGER PRIMARY KEY, name TEXT);

-- +goose Down
DROP TABLE loans;
DROP TABLE members;
DROP TABLE tools;
