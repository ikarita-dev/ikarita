// Package afterimports has a file with an error after its imports.
package afterimports

import "example.com/scanner/tokens"

func broken( {
	return tokens.First
}
