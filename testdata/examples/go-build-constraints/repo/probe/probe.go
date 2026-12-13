// Package probe reads a probe with C code.
package probe

// #include <stdlib.h>
import "C"

import "example.com/sensors/internal/units"

// Probe gives the temperature of the probe.
func Probe() units.Celsius {
	return 19
}
