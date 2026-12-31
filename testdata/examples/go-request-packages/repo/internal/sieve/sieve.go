package sieve

import "example.com/garden/internal/clock"

// Taken says when a person took the sieve.
func Taken() string { return clock.Now() }
