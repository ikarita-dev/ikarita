package rake

import "example.com/garden/internal/clock"

// Taken says when a person took the rake.
func Taken() string { return clock.Now() }
