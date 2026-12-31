package knife

import "example.com/garden/internal/clock"

// Taken says when a person took the knife.
func Taken() string { return clock.Now() }
