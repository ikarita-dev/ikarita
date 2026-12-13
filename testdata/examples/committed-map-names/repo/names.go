// Package names gives the names of the example.
package names

import "example.com/names/api.v2"

// Version gives the version of the API.
func Version() string {
	return api.Version
}
