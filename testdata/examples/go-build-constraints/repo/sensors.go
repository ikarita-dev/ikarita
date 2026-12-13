// Package sensors reads the sensors of the house.
package sensors

import "example.com/sensors/internal/units"

// Read gives the temperature.
func Read() units.Celsius {
	return 20
}
