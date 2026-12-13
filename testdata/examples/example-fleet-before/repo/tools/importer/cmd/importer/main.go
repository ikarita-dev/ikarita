// Command importer reads the trips of a partner and sends them to the fleet.
package main

import (
	"fmt"

	"example.com/fleet/tools/importer/internal/parse"
	"example.com/fleet/tools/importer/internal/send"
)

func main() {
	trips := parse.Trips("trips.csv")
	fmt.Println(send.All(trips))
}
