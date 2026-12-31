package trowel

import "example.com/garden/internal/clock"

// Taken says when a person took the trowel.
func Taken() string { return clock.Now() }
