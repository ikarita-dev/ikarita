// Command sync runs the copy of the product list of the supplier, each night.
package main
import (
	"example.com/shop/tools/sync"
	"example.com/shop/tools/sync/internal/diff"
	"example.com/shop/tools/sync/internal/shopapi"
	"example.com/shop/tools/sync/internal/supplier"

	"github.com/spf13/cobra"
)

func main() {
	root := &cobra.Command{
		Use:   "sync",
		Short: "Copy the product list of the supplier into the shop",
		RunE: func(cmd *cobra.Command, args []string) error {
			wanted, err := supplier.Names()
			if err != nil {
				return err
			}
			current, err := shopapi.Names()
			if err != nil {
				return err
			}
			plan := sync.Plan{
				Add:    diff.Missing(current, wanted),
				Remove: diff.Missing(wanted, current),
			}
			if plan.Empty() {
				return nil
			}
			return shopapi.Apply(plan.Add, plan.Remove)
		},
	}
	_ = root.Execute()
}
