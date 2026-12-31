package gloves

import "example.com/garden/internal/clock"

// Taken says when a person took the gloves.
func Taken() string { return clock.Now() }
