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
    let mut budget = Budget::default();
    let found = ClapCommand.find(&unit, &mut budget);
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(!found.items.is_empty());
    assert!(found.items.len() <= Budget::ITEMS);
    assert!(budget.is_spent());
}

#[test]
fn a_hostile_file_makes_no_label_outside_the_budget() {
    // 2 000 enums with 50 subcommand variants each, each to the next enum.
    let enums = 2_000;
    let mut text =
        String::from("#[derive(Parser)]\nstruct Cli { #[command(subcommand)] sub: E0 }\n");
    for at in 0..enums {
        let next = at + 1;
        let variants: Vec<String> = (0..50)
            .map(|v| format!("#[command(subcommand)] V{v}(E{next})"))
            .collect();
        text.push_str(&format!(
            "#[derive(Subcommand)]\nenum E{at} {{ {} }}\n",
            variants.join(", ")
        ));
    }
    text.push_str(&format!(
        "#[derive(Subcommand)]\nenum E{enums} {{ Leaf }}\n"
    ));
    let unit = unit_of("x", &[("src/main.rs", &text)]);
    let mut budget = Budget::default();
    let walk = find_with(&unit, &mut budget);
    // The labels made stay inside the budget of bytes, and the stack holds
    // at most the variants of the enums of one path.
    assert!(walk.label_bytes <= Budget::BYTES, "{}", walk.label_bytes);
    assert!(walk.peak <= 50 * (enums + 1), "{}", walk.peak);
    println!(
        "clap hostile: {} label bytes, peak stack {} commands of {} bytes",
        walk.label_bytes,
        walk.peak,
        std::mem::size_of::<Command>()
    );
    assert!(budget.is_spent());
}

#[test]
fn each_flattened_enum_is_on_the_path_before_the_variants() {
    let text = "#[derive(Parser)]\nstruct Cli { #[command(subcommand)] sub: Top }\n#[derive(Subcommand)]\nenum Top {\n    #[command(subcommand)]\n    Again(Extra),\n    #[command(flatten)]\n    More(Extra),\n}\n#[derive(Subcommand)]\nenum Extra { Leaf }\n";
    assert_eq!(
        find("x", &[("src/main.rs", text)]),
        ["x leaf src/main.rs:11"]
    );
}

#[test]
fn the_place_of_a_field_is_the_line_of_its_name() {
    let text = "#[derive(Parser)]\nstruct Cli {\n    #[command(subcommand)]\n    pub\n    sub: Missing,\n}\n";
    assert_eq!(
        find("x", &[("src/main.rs", text)]),
        ["! clap subcommands that the map does not find src/main.rs:5"]
    );
}
