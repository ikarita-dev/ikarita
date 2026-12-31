package barrow

import "example.com/garden/internal/clock"

// Taken says when a person took the barrow.
func Taken() string { return clock.Now() }
