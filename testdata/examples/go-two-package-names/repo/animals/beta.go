// Package beta is a second package name in the same folder.
package beta

import "example.com/zoo/keepers"

// Keeper gives the keeper.
func Keeper() string {
	return keepers.First
}
