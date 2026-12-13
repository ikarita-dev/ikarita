// Command count prints the number of items that it gets as arguments.
package main

import (
	"fmt"
	"os"

	"example.com/inventory"
)

func main() {
	fmt.Println(inventory.Count(os.Args[1:]))
}
