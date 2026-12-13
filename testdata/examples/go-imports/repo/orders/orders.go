// Package orders keeps the open orders.
package orders

// #include <stdlib.h>
import "C"

import (
	_ "example.com/market/ledger"
	. "example.com/market/units"
	q "example.com/market/queue"
	"example.com/market/units"
)

import "example.com/market/queue"

// Open gives the number of open orders.
func Open() int {
	return q.Size() + queue.Size() + units.Lot + Lot
}
