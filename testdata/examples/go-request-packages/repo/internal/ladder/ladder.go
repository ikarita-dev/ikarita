package ladder

import "example.com/garden/internal/clock"

// Taken says when a person took the ladder.
func Taken() string { return clock.Now() }
