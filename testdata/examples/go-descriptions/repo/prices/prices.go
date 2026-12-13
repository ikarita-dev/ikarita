//go:build linux

// Package prices computes the price of each product with its tax.
package prices

// WithTax adds the tax to a price in cents.
func WithTax(cents int) int {
	return cents + cents/10
}
