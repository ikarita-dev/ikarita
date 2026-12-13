// Package market matches the orders of buyers and sellers.
package market

import (
	"fmt"

	"example.com/feed/prices"
	"example.com/market/orders"
	"example.com/shared"
	"example.org/money"
)

// Match prints one match.
func Match() {
	fmt.Println(prices.Last(), orders.Open(), shared.Name, money.Zero)
}
