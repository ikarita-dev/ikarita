// Package stock says which tools a member can take.
package stock

import (
	"context"
	"database/sql"

	"example.com/workshop/internal/clock"
	"example.com/workshop/internal/notify"
)

// Lender gives a tool to a member.
type Lender interface {
	Lend(ctx context.Context, tool, member string) error
}

// Shelf is the only lender.
type Shelf struct {
	DB     *sql.DB
	Sender notify.Sender
}

// Lend writes the loan and tells the member.
func (s *Shelf) Lend(ctx context.Context, tool, member string) error {
	query := "INSERT INTO loans (tool_id, member_id, day)"
	query += " VALUES ($1, $2, $3)"
	if _, err := s.DB.ExecContext(ctx, query, tool, member, clock.Today()); err != nil {
		return err
	}
	return s.Sender.Send(member, "Bring it back soon")
}
