package hose

import "example.com/garden/internal/clock"

// Taken says when a person took the hose.
func Taken() string { return clock.Now() }
