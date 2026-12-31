package hoe

import "example.com/garden/internal/clock"

// Taken says when a person took the hoe.
func Taken() string { return clock.Now() }
