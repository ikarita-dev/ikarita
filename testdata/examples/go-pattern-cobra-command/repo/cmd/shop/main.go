// Command shop runs the tools of the shop.
package main

import "github.com/spf13/cobra"

var rootCmd = &cobra.Command{Use: "shop", Short: "Runs the tools of the shop"}
var ordersCmd = &cobra.Command{Use: "orders"}

func main() {
	rootCmd.AddCommand(newImportCmd(), ordersCmd)
	ordersCmd.AddCommand(&cobra.Command{Use: "export [--since date]", RunE: export})
	_ = rootCmd.Execute()
}

func export(cmd *cobra.Command, args []string) error { return nil }
