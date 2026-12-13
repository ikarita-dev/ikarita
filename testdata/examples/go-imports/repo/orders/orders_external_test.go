package orders_test

import (
	"testing"

	"example.com/market/orders"
)

func TestOpenFromOutside(t *testing.T) {
	_ = orders.Open()
}
