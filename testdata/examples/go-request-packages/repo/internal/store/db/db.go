package db

import (
	"example.com/garden/internal/store"
	"example.com/garden/internal/store/db/mysql"
	"example.com/garden/internal/store/db/postgres"
	"example.com/garden/internal/store/db/sqlite"
)

// Open gives the database of the settings.
func Open(name, address string) store.Driver {
	switch name {
	case "mysql":
		return mysql.Open(address)
	case "postgres":
		return postgres.Open(address)
	default:
		return sqlite.Open(address)
	}
}
