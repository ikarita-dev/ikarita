package store

import (
	"context"
	"database/sql"
	"fmt"
)

// Queries has the statements that sqlc wrote.
type Queries struct {
	db *sql.DB
}

// New makes the statements for a database.
func New(db *sql.DB) *Queries {
	return &Queries{db: db}
}

// Export gives each row of a table that the person names.
func (q *Queries) Export(ctx context.Context, table string) (*sql.Rows, error) {
	return q.db.QueryContext(ctx, fmt.Sprintf("SELECT * FROM %s", table))
}

const memberColumns = "id, name"

// Member finds one member.
func (q *Queries) Member(ctx context.Context, id string) *sql.Row {
	return q.db.QueryRowContext(ctx, "SELECT "+memberColumns+" FROM members WHERE id = $1", id)
}

// Visit counts one visit.
func (q *Queries) Visit(ctx context.Context, path string) {
	_, _ = q.db.ExecContext(ctx, "INSERT INTO visits (path) VALUES ($1)", path)
}
