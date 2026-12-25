//! The path of each request of an example (33d, "The example"): the facts
//! of the reader as lines, compared with `expected/request.txt`. A person
//! or an agent writes this file by hand from the code: no update writes
//! it.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

use ikarita_exec::LanguageRunner;
use ikarita_model::{Facts, Reader, Stop, TableAccess, Tree};
use ikarita_reader_rust::RustReader;

use super::harness::{RepoCopy, difference, snapshot};

/// The entry of the reader that the file lists.
const OPEN: &str = "SQL with a table name that is not a fixed text";

/// What one route reaches: false for a stop that is only approximate.
pub type Reached<'f> = BTreeMap<&'f Stop, bool>;

pub fn reached<'f>(facts: &'f Facts, from: &'f Stop) -> Reached<'f> {
    let mut next: HashMap<&Stop, Vec<(&Stop, bool)>> = HashMap::new();
    for step in &facts.steps {
        next.entry(&step.from)
            .or_default()
            .push((&step.to, step.sure));
    }
    let mut found = Reached::new();
    for only_sure in [true, false] {
        let mut front = vec![from];
        let mut seen = BTreeSet::new();
        while let Some(at) = front.pop() {
            if !seen.insert(at) {
                continue;
            }
            found.entry(at).or_insert(only_sure);
            // The class around a method does not run its other methods.
            let whole = |stop: &Stop| stop.member.as_deref().is_none_or(str::is_empty);
            let own = next.get(at).into_iter().flatten();
            let own = own.filter(|own| !whole(at) || whole(own.0));
            front.extend(own.filter(|own| own.1 || !only_sure).map(|own| own.0));
        }
    }
    found
}

pub fn sign(sure: bool) -> &'static str {
    if sure { "" } else { "~" }
}

/// The facts as the lines of `request.txt`, without its comment.
pub fn request_text(facts: &Facts) -> String {
    let mut starts: Vec<_> = facts.starts.iter().collect();
    starts.sort_by(|a, b| (&a.label, &a.place).cmp(&(&b.label, &b.place)));
    let mut text = String::new();
    for start in starts {
        let _ = writeln!(text, "{}", start.label);
        let Some(to) = &start.to else {
            text.push('\n');
            continue;
        };
        let member = to.member.as_deref().unwrap_or_default();
        let _ = writeln!(text, "  answer {} {member}", to.path);
        let found = reached(facts, to);
        let mut lines: [BTreeSet<String>; 5] = Default::default();
        for (stop, sure) in &found {
            let sign = sign(*sure);
            match &stop.member {
                Some(member) if *stop != to => {
                    lines[0].insert(format!("code {} {sign}{member}", stop.path));
                }
                None if stop.path.ends_with(".html") => {
                    lines[1].insert(format!("page {sign}{}", stop.path));
                }
                None if stop.path.ends_with(".sql") => {
                    lines[2].insert(format!("query {sign}{}", stop.path));
                }
                None => {
                    lines[2].insert(format!("browser {sign}{}", stop.path));
                }
                Some(_) => {}
            }
        }
        // The best answer of each table.
        let mut tables: BTreeMap<(TableAccess, &str), bool> = BTreeMap::new();
        for table in &facts.tables {
            if let Some(sure) = found.get(&table.from) {
                let own = tables.entry((table.access, &table.table)).or_default();
                *own |= *sure && table.sure;
            }
        }
        for ((access, table), sure) in tables {
            let (at, word) = match access {
                TableAccess::Read => (3, "read"),
                TableAccess::Write => (4, "write"),
            };
            lines[at].insert(format!("{word} {}{table}", sign(sure)));
        }
        for line in lines.iter().flatten() {
            let _ = writeln!(text, "  {line}");
        }
        text.push('\n');
    }
    text.push_str("helpers\n");
    for helper in helpers(facts) {
        let _ = writeln!(text, "  {helper}");
    }
    text.push_str("\nnot looked for\n");
    for entry in facts.not_looked_for.iter().filter(|own| own.text == OPEN) {
        let place = entry.place.as_ref();
        let line = place.and_then(|place| place.line).unwrap_or(0);
        let path = place.map_or("", |place| &place.path);
        let _ = writeln!(text, "  {OPEN} {path}:{line}");
    }
    text
}

/// The files that a request passes and where it reaches no route, no
/// table and no page (33c, "The helpers").
fn helpers(facts: &Facts) -> BTreeSet<&str> {
    let to = facts.steps.iter().map(|step| &step.to);
    let passed = to.filter(|stop| stop.member.is_some());
    let starts = facts.starts.iter().filter_map(|start| start.to.as_ref());
    let tables = facts.tables.iter().map(|table| &table.from);
    let pages = facts.steps.iter().filter(|step| step.to.member.is_none());
    let own: BTreeSet<&str> = starts
        .chain(tables)
        .chain(pages.map(|step| &step.from))
        .map(|stop| stop.path.as_str())
        .collect();
    let passed: BTreeSet<&str> = passed.map(|stop| stop.path.as_str()).collect();
    passed.difference(&own).copied().collect()
}

/// The facts of the Rust reader for a tree.
///
/// # Errors
///
/// The error of the runner or of the reader, as text.
fn facts_of(tree: &Tree) -> Result<Facts, String> {
    let runner = LanguageRunner::new(&tree.root).map_err(|error| format!("{error:?}"))?;
    RustReader
        .read(tree, &runner)
        .map_err(|error| format!("{error:?}"))
}

#[test]
fn each_request_of_the_example_reaches_what_a_person_found_in_the_code() {
    let facts = compared("rust-request-library");
    // Each request comes in where the routers are joined.
    let mut starts = facts.starts.iter();
    assert!(starts.all(|start| start.way_in == "src/routes.rs"));
}

/// The files for the browser have no fixed address in the page: a function
/// of the App gives it.
#[test]
fn a_page_loads_the_files_that_the_program_holds() {
    compared("rust-request-embedded");
}

/// The facts of an example, after the comparison with its file.
fn compared(name: &str) -> Facts {
    let example = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("testdata/examples")
        .join(name);
    let files = snapshot(&example.join("repo")).expect("the example can be read");
    let copy = RepoCopy::of(&files).expect("the example can be copied");
    let facts = facts_of(&copy.tree).expect("the reader gives facts");
    let expected = fs::read_to_string(example.join("expected/request.txt"));
    let expected = expected.expect("the file is there");
    let expected: Vec<&str> = expected.lines().filter(|line| !is_comment(line)).collect();
    let expected = format!("{}\n", expected.join("\n").trim());
    let found = request_text(&facts);
    assert!(found == expected, "{}", difference(&expected, &found));
    facts
}

pub fn is_comment(line: &str) -> bool {
    line.starts_with('#')
}
