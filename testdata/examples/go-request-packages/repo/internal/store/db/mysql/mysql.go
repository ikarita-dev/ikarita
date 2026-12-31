package mysql

import (
	"database/sql"

	_ "github.com/go-sql-driver/mysql"
)

type database struct{ db *sql.DB }

// Open opens the database.
func Open(address string) *database {
	db, _ := sql.Open("mysql", address)
	return &database{db: db}
}

// DB gives the connections.
func (d *database) DB() *sql.DB { return d.db }
