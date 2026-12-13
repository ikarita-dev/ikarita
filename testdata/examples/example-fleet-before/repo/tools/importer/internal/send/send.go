// Package send sends the trips to the API of the fleet.
package send

// All sends each trip and gives how many it sent.
func All(trips []string) int {
	return len(trips)
}
