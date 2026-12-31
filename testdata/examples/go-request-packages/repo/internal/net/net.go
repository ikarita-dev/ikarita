package net

import "example.com/garden/internal/clock"

// Taken says when a person took the net.
func Taken() string { return clock.Now() }
