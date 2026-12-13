// Package inimports has an error in its imports.
package inimports

import (
	"example.com/scanner/tokens"

func Read() string {
	return tokens.First
}
