package pot

import "example.com/garden/internal/clock"

// Taken says when a person took the pot.
func Taken() string { return clock.Now() }
