use ikarita_model::Budget;

use super::{
    Origin, PATTERNS, RustPattern, RustUnit, Step, Summary, UnitFile, lines, search_all, unit_of,
};

const MAIN: &str = r#"
use clap::{Parser, Subcommand};
#[derive(Parser)]
struct Cli { #[command(subcommand)] command: Commands }
#[derive(Subcommand)]
enum Commands { Serve, Sync }
#[tauri::command]
fn greet() {}
"#;

const ROUTES: &str = r#"
pub fn app() -> Router { Router::new().route("/orders", get(list)) }
#[tool(name = "find")]
async fn find() {}
#[event(fetch)]
async fn fetch() { worker::Router::new().get("/stock", stock).run(req, env).await }
#[derive(Template)]
#[template(path = "orders.html")]
struct Orders;
"#;

const FILES: [(&str, &str); 2] = [("src/main.rs", MAIN), ("src/routes.rs", ROUTES)];

/// What each pattern finds alone, as lines.
fn alone() -> Vec<Vec<String>> {
    PATTERNS
        .iter()
        .map(|pattern| lines(&pattern.find(&unit_of("app", &FILES), &mut Budget::default())))
        .collect()
}

#[test]
fn each_file_is_parsed_one_time_for_all_the_patterns() {
    // A file with no summaries from the walk is parsed one more time, and
    // its tree goes to all the patterns (04b, "The memory of the
    // reader"): one parse, not one parse for each pattern.
    let mut unit = unit_of("app", &FILES);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), FILES.len());
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
    assert!(found.iter().all(|lines| !lines.is_empty()));
}

#[test]
fn the_summaries_of_the_walk_are_not_parsed_again() {
    // The reader takes the summaries while it holds the tree of a file for
    // the walk; then the unit needs no parse at all.
    let files = FILES
        .iter()
        .map(|(path, text)| {
            let (_, syntax) = crate::source::parse_full(text.as_bytes());
            let mut syntax = syntax.expect("the test file parses");
            super::without_tests(&mut syntax);
            let summaries = PATTERNS
                .iter()
                .map(|pattern| pattern.summary(path, &syntax))
                .collect();
            UnitFile {
                path: (*path).to_owned(),
                origin: Origin::Summed(summaries),
            }
        })
        .collect();
    let mut unit = RustUnit::new("app".to_owned(), files);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), 0);
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
}

#[test]
fn the_summary_of_a_file_stays_within_one_budget() {
    // A file with more items than a budget allows: its summary holds at
    // most the items of one budget and the end, so the summaries of many
    // such files stay small, and the crate ends at the same item.
    let text = "#[tool]\nfn f() {}\n".repeat(Budget::ITEMS + 10);
    let (_, syntax) = crate::source::parse_full(text.as_bytes());
    let syntax = syntax.expect("the test file parses");
    let Summary::Steps(steps) = super::rmcp::RmcpTool.summary("src/lib.rs", &syntax) else {
        panic!("steps");
    };
    assert_eq!(steps.len(), Budget::ITEMS + 1);
    assert!(matches!(steps.last(), Some(Step::End)));
    let unit = unit_of("x", &[("src/a.rs", &text), ("src/b.rs", &text)]);
    let mut budget = Budget::default();
    let found = super::rmcp::RmcpTool.find(&unit, &mut budget);
    assert_eq!(found.items.len(), Budget::ITEMS);
    assert!(found.items.iter().all(|item| item.place.path == "src/a.rs"));
    assert!(budget.is_spent());
}
