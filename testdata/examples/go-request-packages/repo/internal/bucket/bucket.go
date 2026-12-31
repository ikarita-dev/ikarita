package bucket

import "example.com/garden/internal/clock"

// Taken says when a person took the bucket.
func Taken() string { return clock.Now() }
