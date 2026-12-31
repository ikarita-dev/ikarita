package dibber

import "example.com/garden/internal/clock"

// Taken says when a person took the dibber.
func Taken() string { return clock.Now() }
