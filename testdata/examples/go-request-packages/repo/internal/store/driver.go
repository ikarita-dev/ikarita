package store

import "database/sql"

// Driver is a database with the plants.
type Driver interface {
	DB() *sql.DB
}
