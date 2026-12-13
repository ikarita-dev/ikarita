// Package report makes the report of the day.
package report

import "github.com/spf13/cobra"

// Command is the command of the report. A different Go package adds it.
func Command() *cobra.Command {
	cmd := &cobra.Command{Use: "report", RunE: run}
	return cmd
}

func run(cmd *cobra.Command, args []string) error { return nil }
