package main

import "github.com/spf13/cobra"

func newImportCmd() *cobra.Command {
	cmd := &cobra.Command{Use: "import <file>", Args: cobra.ExactArgs(1), RunE: runImport}
	return cmd
}

func runImport(cmd *cobra.Command, args []string) error { return nil }
