package checks_test

import (
	"testing"

	"example.com/ledger"
)

func TestReport(t *testing.T) {
	_ = ledger.Total([]int{1})
}
