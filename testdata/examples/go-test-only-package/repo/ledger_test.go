package ledger

import (
	"testing"

	"example.com/ledger/internal/audit"
)

func TestTotal(t *testing.T) {
	audit.Check(t.Name())
}
