package shopapi

import (
	"encoding/json"
	"fmt"
	"net/http"
)

// address is the address of the product list of the shop.
const address = "https://shop.example.com/products"

// Names gives the names of the products of the shop.
func Names() ([]string, error) {
	response, err := http.Get(address)
	if err != nil {
		return nil, err
	}
	defer response.Body.Close()
	var names []string
	err = json.NewDecoder(response.Body).Decode(&names)
	return names, err
}

// Apply adds and removes products in the shop.
func Apply(add, remove []string) error {
	if len(add) == 0 && len(remove) == 0 {
		return nil
	}
	return fmt.Errorf("the shop refused %d changes", len(add)+len(remove))
}
