use ikarita_model::Budget;

use super::*;
use crate::patterns::{lines, unit_of};

fn find(files: &[(&str, &str)]) -> Vec<String> {
    lines(&CobraCommand.find(&unit_of(files), &mut Budget::default()))
}

#[test]
fn the_example_of_the_spec() {
    let main = r#"package main

import "github.com/spf13/cobra"

var rootCmd = &cobra.Command{Use: "shop", Short: "Runs the tools of the shop"}
var ordersCmd = &cobra.Command{Use: "orders"}

func main() {
	rootCmd.AddCommand(newImportCmd(), ordersCmd)
	ordersCmd.AddCommand(&cobra.Command{Use: "export [--since date]", RunE: export})
	_ = rootCmd.Execute()
}
"#;
    let import = r#"package main

import "github.com/spf13/cobra"

func newImportCmd() *cobra.Command {
	cmd := &cobra.Command{Use: "import <file>", Args: cobra.ExactArgs(1), RunE: runImport}
	return cmd
}
"#;
    assert_eq!(
        find(&[("cmd/shop/import.go", import), ("cmd/shop/main.go", main)]),
        [
            "shop import cmd/shop/import.go:6",
            "shop orders export cmd/shop/main.go:10",
        ]
    );
}

#[test]
fn each_case_of_the_rules() {
    let text = r#"package main

import (
	"github.com/spf13/cobra"
	"example.com/other"
)

var (
	root = &cobra.Command{
		Use: "tool",
		Run: run,
	}
	shared = &cobra.Command{Use: "shared", Run: run}
	a      = &cobra.Command{Use: "a"}
	b      = &cobra.Command{Use: "b"}
	noName = &cobra.Command{Short: "no use"}
)

func main() {
	root.AddCommand(a, b, other.Cmd(), cmds...)
	a.AddCommand(shared)
	b.AddCommand(shared, noName)
	shared.AddCommand(a)
	unknown().AddCommand(&cobra.Command{Use: "lost"})
}
"#;
    assert_eq!(
        find(&[("main.go", text)]),
        [
            "lost main.go:24",
            "tool a shared main.go:13",
            "tool b shared main.go:13",
            "tool main.go:10",
            "! cobra commands whose Use is not a string literal main.go:16",
            "! cobra subcommands that the map does not find main.go:20",
            "! cobra subcommands that the map does not find main.go:20",
            "! cobra subcommands that the map does not find main.go:24",
        ]
    );
}

#[test]
fn a_tree_with_many_paths_stops_at_the_budget() {
    // Each command adds the next one two times: 2^40 paths.
    let mut text = String::from("package main\n\nimport \"github.com/spf13/cobra\"\n\n");
    for at in 0..=40 {
        text.push_str(&format!(
            "var c{at} = &cobra.Command{{Use: \"c{at}\", Run: run}}\n"
        ));
    }
    text.push_str("\nfunc main() {\n");
    for at in 0..40 {
        let next = at + 1;
        text.push_str(&format!("\tc{at}.AddCommand(c{next}, c{next})\n"));
    }
    text.push_str("}\n");
    let unit = unit_of(&[("main.go", &text)]);
    let started = std::time::Instant::now();
    let found = CobraCommand.find(&unit, &mut Budget::default());
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(!found.items.is_empty());
    assert!(found.items.len() < 1 << 20);
}

#[test]
fn the_pattern_stops_at_its_budget() {
    let text = "package main\n\nimport \"github.com/spf13/cobra\"\n\nvar a = &cobra.Command{Use: \"a\"}\nvar b = &cobra.Command{Use: \"b\"}\n";
    let mut budget = Budget::new(1, 100, 100);
    let found = CobraCommand.find(&unit_of(&[("main.go", text)]), &mut budget);
    assert_eq!(found.items.len(), 1);
    assert!(budget.is_spent());
}

#[test]
fn cobra_turns_on_only_for_its_exact_path() {
    let accept = CobraCommand.library().expect("cobra has a library");
    assert!(accept("github.com/spf13/cobra"));
    assert!(!accept("github.com/spf13/cobra/doc"));
    assert!(!accept("github.com/spf13/cobra-cli"));
}
