package postgres

import (
	"database/sql"

	_ "github.com/lib/pq"
)

type database struct{ db *sql.DB }

// Open opens the database.
func Open(address string) *database {
	db, _ := sql.Open("postgres", address)
	return &database{db: db}
}

// DB gives the connections.
func (d *database) DB() *sql.DB { return d.db }
