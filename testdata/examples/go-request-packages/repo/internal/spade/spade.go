package spade

import "example.com/garden/internal/clock"

// Taken says when a person took the spade.
func Taken() string { return clock.Now() }
