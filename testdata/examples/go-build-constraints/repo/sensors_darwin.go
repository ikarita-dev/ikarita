package sensors

import "example.com/sensors/internal/mac"

// ReadMac gives the temperature on a Mac.
func ReadMac() int {
	return mac.Temperature()
}
