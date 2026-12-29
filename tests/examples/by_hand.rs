//! What a person found in the code of an example, written in its folder
//! `expected/` before the program ran (39b). No update writes these files:
//! `differs.txt` says what an address uses now that it did not use before,
//! `tables.txt` where each table is made, and `to-check.txt` which addresses
//! can use a file.

use std::fmt::Write as _;
use std::fs;

use ikarita_core::{Used, WayUse};
use ikarita_model::Interface;

use super::frameworks::{different, made, repo_of};
use super::harness::difference;
use super::request::{is_comment, sign};

/// The lines of an expected file with no comment.
fn expected(example: &str, file: &str) -> String {
    let path = repo_of(example).with_file_name("expected").join(file);
    let text = fs::read_to_string(&path).expect("the file is there");
    let lines: Vec<&str> = text.lines().filter(|line| !is_comment(line)).collect();
    lines.join("\n").trim().to_owned()
}

fn compare(example: &str, file: &str, found: &str) {
    let expected = expected(example, file);
    let found = found.trim();
    assert!(
        found == expected,
        "{example}/{file}\n{}",
        difference(&expected, found)
    );
}

fn uses(text: &mut String, start: char, all: &[Used]) {
    for own in all {
        let words = match &own.what {
            WayUse::Reads(name) => format!("reads {name}"),
            WayUse::Writes(name) => format!("writes {name}"),
            other => format!("{other:?}"),
        };
        let _ = writeln!(text, "  {start} {}{words}", sign(own.sure));
    }
}

const PAIRS: [&str; 3] = [
    "php-cakephp-migrations",
    "php-laravel-migrations",
    "rust-request-migrations",
];

#[test]
fn an_address_uses_after_a_change_what_a_person_found_in_the_code() {
    for example in PAIRS {
        let found = different(example);
        let mut all: Vec<(String, String)> = Vec::new();
        for own in &found.changed {
            let mut text = String::new();
            uses(&mut text, '+', &own.new);
            uses(&mut text, '-', &own.no_longer);
            all.push((own.label.clone(), text));
        }
        for own in &found.same_way {
            all.push((
                own.label.clone(),
                "  the same uses, another code\n".to_owned(),
            ));
        }
        for (_, label) in found.new.iter().chain(&found.not_found) {
            all.push((label.clone(), "  only at one of the points\n".to_owned()));
        }
        all.sort();
        let all = all
            .into_iter()
            .map(|(label, text)| format!("{label}\n{text}"));
        let text: Vec<String> = all.collect();
        compare(example, "differs.txt", &text.join("\n"));
    }
}

#[test]
fn each_table_is_made_where_a_person_found_it() {
    for example in PAIRS {
        let mut text = String::new();
        for own in made(example).tables_made {
            let _ = write!(text, "{}", own.table);
            for place in &own.places {
                let _ = write!(text, " {}:{}", place.path, place.line.unwrap_or(0));
            }
            text.push('\n');
            if let Some(columns) = &own.columns {
                let names: Vec<&str> = columns.list.iter().map(|own| &*own.name).collect();
                let _ = writeln!(text, "  columns {}", names.join(", "));
            }
            if let Some(keys) = own.relations.as_ref().filter(|own| !own.to.is_empty()) {
                let _ = writeln!(text, "  points to {}", keys.to.join(", "));
            }
        }
        compare(example, "tables.txt", &text);
    }
}

#[test]
fn a_file_of_the_rails_example_has_the_addresses_that_a_person_found() {
    let example = "ruby-rails-workshop";
    let made = made(example);
    let entries = made.map.parts.iter().flat_map(|part| &part.entry_points);
    let labels = entries.filter(|own| own.interface == Interface::Rest);
    let labels: Vec<&str> = labels.map(|own| &*own.label).collect();
    let mut text = String::new();
    let wanted = expected(example, "to-check.txt");
    let files = wanted.lines().filter(|line| line.starts_with("app/"));
    for path in files {
        let _ = writeln!(text, "{path}");
        let Some(file) = made.reach.files.get(path) else {
            text.push('\n');
            continue;
        };
        let lists = [(&file.sure, true), (&file.approximate, false)];
        let mut lines: Vec<String> = Vec::new();
        for (numbers, sure) in lists {
            let names = numbers.iter().filter_map(|own| labels.get(*own as usize));
            lines.extend(names.map(|own| format!("  {}{own}\n", sign(sure))));
        }
        lines.sort();
        text.push_str(&lines.concat());
        text.push('\n');
    }
    compare(example, "to-check.txt", &text);
}

/// The lines of 39d: what is in the repository and not on the map.
const NOT_SILENT: [&str; 5] = [
    "no CREATE TABLE of the repository makes",
    "Go files outside a module",
    "Rust files outside a Cargo package",
    "git submodule",
    "with no db/schema.rb and no db/structure.sql",
];

#[test]
fn a_route_or_a_table_that_is_missing_has_the_line_that_a_person_expects() {
    for example in [
        "nothing-silent-axum",
        "nothing-silent-go",
        "nothing-silent-rails",
    ] {
        let mut text = String::new();
        for own in &made(example).map.not_looked_for {
            if !NOT_SILENT.iter().any(|end| own.text.contains(end)) {
                continue;
            }
            let place = own.place.as_ref().map_or("-".to_owned(), |place| {
                let line = place.line.map_or(String::new(), |line| format!(":{line}"));
                format!("{}{line}", place.path)
            });
            let _ = writeln!(text, "{place} {}", own.text);
        }
        compare(example, "not-looked-for.txt", &text);
    }
}
