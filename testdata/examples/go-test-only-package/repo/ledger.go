// Package ledger keeps the entries of the books.
package ledger

// Total adds the entries.
func Total(entries []int) int {
	sum := 0
	for _, entry := range entries {
		sum += entry
	}
	return sum
}
