use crate::patterns::{lines, unit_of};

use super::*;

fn find(package: &str, files: &[(&str, &str)]) -> Vec<String> {
    lines(&ClapCommand.find(&unit_of(package, files), &mut Budget::default()))
}

#[test]
fn the_example_of_the_spec() {
    let text = r#"#[derive(Parser)]
struct Cli { #[command(subcommand)] command: Commands }
#[derive(Subcommand)]
enum Commands { #[command(subcommand)] Orders(OrdersCommand), Sync }
#[derive(Subcommand)]
enum OrdersCommand { Export, ListOpen }
"#;
    assert_eq!(
        find("jobs-cli", &[("src/main.rs", text)]),
        [
            "jobs-cli orders export src/main.rs:6",
            "jobs-cli orders list-open src/main.rs:6",
            "jobs-cli sync src/main.rs:4",
        ]
    );
}

#[test]
fn each_case_of_the_rules() {
    let main = r#"
#[derive(Parser)]
#[command(name = "tool")]
pub struct Cli {
    #[command(subcommand)]
    command: Option<Box<Top>>,
}
#[derive(Subcommand)]
#[command(rename_all = "snake_case")]
enum Top {
    ExportCsv,
    #[command(name = "go")]
    Run(RunArgs),
    #[command(skip)]
    Hidden,
    #[clap(external_subcommand)]
    Other(Vec<String>),
    #[command(flatten)]
    More(Extra),
    Nested { #[command(subcommand)] inner: Inner },
    #[command(subcommand)]
    Lost(Missing),
    #[command(subcommand)]
    Again(Top),
}
#[derive(Args)]
struct RunArgs { #[command(subcommand)] mode: Option<Mode> }
"#;
    let other = r#"
#[derive(Subcommand)]
enum Extra { Plus }
#[derive(Subcommand)]
enum Inner { Deep }
#[derive(Subcommand)]
enum Mode { Fast, Slow }
#[derive(clap::Parser)]
struct Single { path: String }
"#;
    assert_eq!(
        find("tools", &[("src/main.rs", main), ("src/other.rs", other)]),
        [
            "tool export_csv src/main.rs:11",
            "tool go fast src/other.rs:7",
            "tool go slow src/other.rs:7",
            "tool go src/main.rs:13",
            "tool nested deep src/other.rs:5",
            "tool plus src/other.rs:3",
            "tool src/main.rs:4",
            "tools src/other.rs:9",
            "! clap subcommands that the map does not find src/main.rs:22",
        ]
    );
}

#[test]
fn the_enum_in_the_same_file_comes_first() {
    let a = "#[derive(Subcommand)] enum Sub { One }\n";
    let b = "#[derive(Parser)] struct Cli { #[command(subcommand)] sub: Sub }\n#[derive(Subcommand)] enum Sub { Two }\n";
    assert_eq!(
        find("x", &[("src/a.rs", a), ("src/b.rs", b)]),
        ["x two src/b.rs:2"]
    );
}

#[test]
fn a_root_with_a_missing_enum_is_not_an_entry_point() {
    let text =
        "#[derive(Parser)]\nstruct Cli {\n    #[command(subcommand)]\n    sub: other::Sub,\n}\n";
    assert_eq!(
        find("x", &[("src/main.rs", text)]),
        ["! clap subcommands that the map does not find src/main.rs:4"]
    );
}

#[test]
fn a_tree_with_many_paths_stops_at_the_budget() {
    // Each enum has two variants with the next enum: 2^40 paths.
    let mut text =
        String::from("#[derive(Parser)]\nstruct Cli { #[command(subcommand)] sub: E0 }\n");
    for at in 0..40 {
        let next = at + 1;
        text.push_str(&format!(
            "#[derive(Subcommand)]\nenum E{at} {{ #[command(subcommand)] A(E{next}), #[command(subcommand)] B(E{next}) }}\n"
        ));
    }
    text.push_str("#[derive(Subcommand)]\nenum E40 { Leaf }\n");
    let unit = unit_of("x", &[("src/main.rs", &text)]);
    let started = std::time::Instant::now();
    let found = ClapCommand.find(&unit, &mut Budget::default());
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(!found.items.is_empty());
    assert!(found.items.len() < 1 << 20);
}
