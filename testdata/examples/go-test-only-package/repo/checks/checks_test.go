package checks

import (
	"testing"

	"example.com/ledger/internal/audit"
)

func TestAudit(t *testing.T) {
	audit.Check("books")
}
