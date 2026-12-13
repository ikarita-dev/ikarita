// Command loadgen sends many made-up trips to a test copy of the fleet.
package main

import (
	"fmt"

	"example.com/fleet/tools/loadgen/internal/plan"
)

func main() {
	fmt.Println(plan.Steps(10))
}
