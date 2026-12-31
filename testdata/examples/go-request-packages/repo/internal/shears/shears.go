package shears

import "example.com/garden/internal/clock"

// Taken says when a person took the shears.
func Taken() string { return clock.Now() }
