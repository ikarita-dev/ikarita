// Package supplier reads the product list of the supplier.
package supplier

import (
	"bufio"
	"os"
)

// Names gives the names of the products in the file of the supplier, one
// name on each line.
func Names() ([]string, error) {
	file, err := os.Open("supplier.txt")
	if err != nil {
		return nil, err
	}
	defer file.Close()
	var names []string
	scanner := bufio.NewScanner(file)
	for scanner.Scan() {
		names = append(names, scanner.Text())
	}
	return names, scanner.Err()
}
