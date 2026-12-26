use ikarita_model::{CrateKey, Facts, TableAccess};

use super::*;
use crate::parts::{TreeFiles, add_crate};
use crate::source::Sources;
use crate::uses::tests::{a_crate, target};

mod calls;
mod extra;
mod prefixes;
mod queries;
mod routes;

/// The facts of one crate with axum in the root folder, from the texts of
/// its files; `src/lib.rs` is its root.
fn facts_of(texts: &[(&str, &str)]) -> (Facts, RequestFacts) {
    facts_with(&["axum"], texts)
}

fn facts_with(uses: &[&str], texts: &[(&str, &str)]) -> (Facts, RequestFacts) {
    let set: BTreeSet<String> = texts.iter().map(|(path, _)| (*path).to_owned()).collect();
    let read = |path: &str| {
        let mut texts = texts.iter();
        texts
            .find(|(own, _)| *own == path)
            .map(|(_, text)| (*text).to_owned())
    };
    let files = TreeFiles {
        set: &set,
        read: &read,
    };
    let mut item = a_crate("app", vec![target("app", "src/lib.rs", true)], uses, &[]);
    item.folder = String::new();
    let mut sources = Sources::new(std::path::PathBuf::from("/nonexistent"));
    sources.follow(true);
    for (path, text) in texts.iter().filter(|(path, _)| path.ends_with(".rs")) {
        let file = sources.insert_text(path, text);
        assert!(!file.syntax_error, "the file {path} parses");
    }
    let mut facts = Facts::default();
    let code = add_crate(
        &item,
        &CrateKey::new("app"),
        &files,
        &mut sources,
        &mut facts,
    );
    let code = code.expect("valid names");
    let request = request_facts(
        &[item],
        &[code],
        &sources.outlines(),
        &Files {
            set: &set,
            read: &read,
        },
        (&[], &[]),
        Parts {
            crates: &[(0, facts.parts.len())],
            all: &mut facts.parts,
        },
    );
    (facts, request)
}

/// The routes as lines `<label> <place>`, then the entries of the cases.
fn routes(texts: &[(&str, &str)]) -> Vec<String> {
    let (_, request) = facts_of(texts);
    let at = |place: &Place| format!("{}:{}", place.path, place.line.unwrap_or(0));
    let starts = request.starts.iter();
    let mut lines: Vec<String> = starts
        .map(|start| format!("{} {}", start.label, at(&start.place)))
        .collect();
    lines.sort();
    let entries = request.entries.iter();
    let mut entries: Vec<String> = entries
        .map(|entry| {
            let place = entry.place.as_ref().map(at).unwrap_or_default();
            format!("! {} {place}", entry.text)
        })
        .collect();
    entries.sort();
    lines.extend(entries);
    lines
}

/// What the handlers of `src/lib.rs` reach: `>` for each function, `r` and
/// `w` for each table, with `~` for one that is approximate.
fn reached(text: &str) -> Vec<String> {
    let (_, request) = facts_of(&[("src/lib.rs", text)]);
    let sign = |sure| if sure { "" } else { "~" };
    let steps = request.steps.iter().map(|step| {
        let to = step.to.member.as_deref().unwrap_or(&step.to.path);
        format!("> {}{to}", sign(step.sure))
    });
    let tables = request.tables.iter().map(|own| {
        let access = match own.access {
            TableAccess::Read => "r",
            TableAccess::Write => "w",
        };
        format!("{access} {}{}", sign(own.sure), own.table)
    });
    let mut lines: Vec<String> = steps.chain(tables).collect();
    lines.sort();
    lines.dedup();
    lines
}
