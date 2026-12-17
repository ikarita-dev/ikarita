// Package report reads each form of a variable.
package report

import (
	sys "os"

	"github.com/stripe/stripe-go/v82/customer"
)

// Run reads the variables.
func Run() {
	_ = sys.Getenv("STRIPE_GO_GETENV")
	_, _ = sys.LookupEnv("STRIPE_GO_LOOKUP")
	name := "STRIPE_GO_NOT_FIXED"
	_ = sys.Getenv(name)
	_ = customer.Get
}
