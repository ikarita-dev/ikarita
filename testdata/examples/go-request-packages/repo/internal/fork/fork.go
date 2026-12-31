package fork

import "example.com/garden/internal/clock"

// Taken says when a person took the fork.
func Taken() string { return clock.Now() }
