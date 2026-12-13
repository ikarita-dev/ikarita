package ledger_test

import (
	"testing"

	"example.com/ledger"
)

func TestTotalOfNone(t *testing.T) {
	_ = ledger.Total(nil)
}
