// Package diff compares the product list of the shop with the list of the supplier.
package diff

// Missing gives each name of want that have does not hold, in the order of want.
func Missing(have, want []string) []string {
	held := make(map[string]bool, len(have))
	for _, name := range have {
		held[name] = true
	}
	var missing []string
	for _, name := range want {
		if !held[name] {
			missing = append(missing, name)
		}
	}
	return missing
}
