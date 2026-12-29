//! The path of each request of the examples of CakePHP and of Laravel
//! (35a, "The tests"): the facts of the reader as lines, compared with
//! `expected/request.txt`. A person or an agent writes this file by hand
//! from the code: no update writes it.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use ikarita_exec::LanguageRunner;
use ikarita_model::{Facts, Reader, Stop, TableAccess};
use ikarita_reader_php::PhpReader;

use super::harness::{RepoCopy, difference, snapshot};
use super::request::{is_comment, reached, sign};

/// The facts as the lines of `request.txt`, without its comment.
fn request_text(facts: &Facts) -> String {
    let mut starts: Vec<_> = facts.starts.iter().collect();
    starts.sort_by(|a, b| (&a.label, &a.place).cmp(&(&b.label, &b.place)));
    let mut text = String::new();
    // A class has the methods of its base class with no code of its own.
    let code: BTreeSet<&Stop> = facts.functions.iter().map(|own| &own.at).collect();
    for start in starts {
        let _ = writeln!(text, "{}", start.label);
        let Some(to) = &start.to else {
            text.push('\n');
            continue;
        };
        let member = to.member.as_deref().unwrap_or_default();
        let _ = writeln!(text, "  answer {} {member}", to.path);
        let found = reached(facts, to);
        let mut lines: [BTreeSet<String>; 4] = Default::default();
        for (stop, sure) in &found {
            let member = stop.member.as_deref().filter(|_| code.contains(stop));
            if let Some(member) = member.filter(|_| *stop != to) {
                lines[0].insert(format!("code {} {}{member}", stop.path, sign(*sure)));
            }
        }
        let mut tables: BTreeMap<(TableAccess, &str), bool> = BTreeMap::new();
        for table in &facts.tables {
            if let Some(sure) = found.get(&table.from) {
                let own = tables.entry((table.access, &table.table)).or_default();
                *own |= *sure && table.sure;
            }
        }
        for ((access, table), sure) in tables {
            let (at, word) = match access {
                TableAccess::Read => (1, "read"),
                TableAccess::Write => (2, "write"),
            };
            lines[at].insert(format!("{word} {}{table}", sign(sure)));
        }
        for open in facts
            .open_queries
            .iter()
            .filter(|open| found.contains_key(&open.from))
        {
            let line = open.place.line.unwrap_or(0);
            lines[3].insert(format!("open {}:{line}", open.place.path));
        }
        for line in lines.iter().flatten() {
            let _ = writeln!(text, "  {line}");
        }
        text.push('\n');
    }
    format!("{}\n", text.trim_end())
}

/// Compares one example with the file that a person wrote.
fn compare(name: &str) {
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name);
    let files = snapshot(&example.join("repo")).expect("the example can be read");
    let copy = RepoCopy::of(&files).expect("the example can be copied");
    let runner = LanguageRunner::new(&copy.tree.root).expect("a runner");
    let facts = PhpReader
        .read(&copy.tree, &runner)
        .expect("the reader gives facts");
    let expected = fs::read_to_string(example.join("expected/request.txt"));
    let expected = expected.expect("the file is there");
    let expected: Vec<&str> = expected.lines().filter(|line| !is_comment(line)).collect();
    let expected = format!("{}\n", expected.join("\n").trim());
    let found = request_text(&facts);
    assert!(
        found == expected,
        "{name}\n{}",
        difference(&expected, &found)
    );
}

#[test]
fn each_request_of_the_cakephp_example_reaches_what_a_person_found_in_the_code() {
    compare("php-cakephp-workshop");
    compare("php-cakephp-migrations-before");
    compare("php-cakephp-migrations");
}

#[test]
fn each_request_of_the_laravel_example_reaches_what_a_person_found_in_the_code() {
    compare("php-laravel-theatre");
    compare("php-laravel-migrations-before");
    compare("php-laravel-migrations");
}
