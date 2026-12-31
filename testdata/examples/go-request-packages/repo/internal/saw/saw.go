package saw

import "example.com/garden/internal/clock"

// Taken says when a person took the saw.
func Taken() string { return clock.Now() }
