package clock

import "time"

// Now gives the time as a text.
func Now() string { return time.Now().Format(time.RFC3339) }
