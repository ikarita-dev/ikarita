// Command tools holds the small tools of the staff.
package main

import (
	"github.com/spf13/cobra"

	"example.com/cobracmds/internal/report"
)

var root = &cobra.Command{Use: "tools"}

var cache = &cobra.Command{
	Use: "cache",
	Run: run,
}

var clear = &cobra.Command{Use: "clear", Run: run}

func newSync() *cobra.Command {
	return &cobra.Command{Use: "sync [flags]", Run: run}
}

func main() {
	syncCmd := newSync()
	root.AddCommand(cache, syncCmd, report.Command(), &cobra.Command{Short: "has no Use"})
	cache.AddCommand(clear)
	syncCmd.AddCommand(clear)
	clear.AddCommand(cache)
	_ = root.Execute()
}

func run(cmd *cobra.Command, args []string) {}
