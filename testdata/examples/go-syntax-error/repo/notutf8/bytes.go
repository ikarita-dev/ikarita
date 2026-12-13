// Package notutf8 has a byte that is not UTF-8: ÿ.
package notutf8

import "example.com/scanner/tokens"

// Read gives a token.
func Read() string {
	return tokens.First
}
