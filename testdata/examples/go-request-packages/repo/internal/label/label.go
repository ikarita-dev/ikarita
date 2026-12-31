package label

import "example.com/garden/internal/clock"

// Taken says when a person took the label.
func Taken() string { return clock.Now() }
