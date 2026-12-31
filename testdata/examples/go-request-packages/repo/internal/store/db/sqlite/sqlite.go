package sqlite

import "database/sql"

type database struct{ db *sql.DB }

// Open opens the database.
func Open(address string) *database {
	db, _ := sql.Open("sqlite", address)
	return &database{db: db}
}

// DB gives the connections.
func (d *database) DB() *sql.DB { return d.db }
