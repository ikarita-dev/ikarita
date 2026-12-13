// Package catalog keeps the list of products of the shop.
//
//go:generate stringer -type=Kind
// Each product has a kind and a price.
package catalog

// Kind is the kind of a product.
type Kind int
