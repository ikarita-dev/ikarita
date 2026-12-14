use ikarita_model::Budget;

use super::{Origin, PATTERNS, RustUnit, UnitFile, lines, search_all, unit_of};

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
async fn fetch() {}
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
    // The sweep goes over the files one time and gives each tree to each
    // pattern (04b, "The memory of the reader"): a file that the reader
    // did not keep is parsed again one time, not one time for each
    // pattern.
    let mut unit = unit_of("app", &FILES);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), FILES.len());
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
    assert!(found.iter().all(|lines| !lines.is_empty()));
}

#[test]
fn a_kept_tree_is_not_parsed_again() {
    let files = FILES
        .iter()
        .map(|(path, text)| {
            let (_, syntax) = crate::source::parse_full(text.as_bytes());
            let mut syntax = syntax.expect("the test file parses");
            super::without_tests(&mut syntax);
            UnitFile {
                path: (*path).to_owned(),
                origin: Origin::Kept(syntax),
            }
        })
        .collect();
    let mut unit = RustUnit::new("app".to_owned(), files);
    let found = search_all(&mut unit, &PATTERNS);
    assert_eq!(unit.parses(), 0);
    let found: Vec<Vec<String>> = found.iter().map(|(found, _)| lines(found)).collect();
    assert_eq!(found, alone());
}
