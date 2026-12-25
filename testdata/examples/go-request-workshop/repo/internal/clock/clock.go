// Package clock gives the day in the time zone of the workshop.
package clock

import "time"

// Today is the day of the workshop.
func Today() string {
	return time.Now().Format(time.DateOnly)
}
