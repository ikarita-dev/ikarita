// Package garden plans the beds of a garden.
package garden

import "example.com/garden/internal/soil"

// Beds gives the number of beds that the soil allows.
func Beds() int {
	return soil.Depth() / 10
}
