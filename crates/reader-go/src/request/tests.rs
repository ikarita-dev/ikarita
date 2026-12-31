//! The path of a request in small Go programs (33e).

use ikarita_model::{Folder, Output, PartFact, Place, StableName, TableAccess};

use super::*;
use crate::kinds::GO_PACKAGE;
use crate::parse::GoParser;

mod answers;
mod data;
mod found;
mod routes;
mod through;

/// The packages of the module `example.com/app` with these files, and what
/// their requests give.
fn facts(files: &[(&str, &str)]) -> (RequestFacts, Vec<ReadPackage>) {
    let mut parser = GoParser::new().expect("the grammar loads");
    let mut packages: Vec<ReadPackage> = Vec::new();
    for (path, text) in files.iter().filter(|own| own.0.ends_with(".go")) {
        let file = parser.parse(text.as_bytes()).expect("the file parses");
        let folder = path.rsplit_once('/').map_or(".", |own| own.0);
        let import_path = match folder {
            "." => "example.com/app".to_owned(),
            folder => format!("example.com/app/{folder}"),
        };
        let content = ((*path).to_owned(), file);
        if let Some(own) = packages
            .iter_mut()
            .find(|own| own.import_path == import_path)
        {
            own.content.push(content);
            continue;
        }
        let folder = Folder::new(folder).expect("the folder is valid");
        let mut part = PartFact::new(
            StableName::of_go_package(&folder),
            &GO_PACKAGE,
            ".",
            Place::file(path),
        );
        if text.contains("package main\n") {
            part.outputs = vec![Output::Binary];
        }
        packages.push(ReadPackage {
            part,
            import_path,
            content: vec![content],
            broken: Vec::new(),
            refused: Vec::new(),
            second: Vec::new(),
            pattern_entries: Vec::new(),
        });
    }
    let all: Vec<String> = files.iter().map(|own| own.0.to_owned()).collect();
    let read = |path: &str| {
        let own = files.iter().find(|own| own.0 == path);
        own.map(|own| own.1.to_owned())
    };
    let facts = request_facts(&mut packages, &all, &read, &[], &["."]);
    (facts, packages)
}

/// The labels with their places, then the entries with a place.
fn routes(files: &[(&str, &str)]) -> Vec<String> {
    let (facts, _) = facts(files);
    let at = |place: &Place| format!("{}:{}", place.path, place.line.unwrap_or(0));
    let mut labels: Vec<String> = facts
        .starts
        .iter()
        .map(|own| format!("{} {}", own.label, at(&own.place)))
        .collect();
    labels.sort();
    let entries = facts.entries.iter();
    let mut entries: Vec<String> = entries
        .filter_map(|own| Some(format!("! {} {}", own.text, at(own.place.as_ref()?))))
        .collect();
    entries.sort();
    labels.extend(entries);
    labels
}

/// The function that answers each route.
fn answers(files: &[(&str, &str)]) -> Vec<String> {
    let (facts, _) = facts(files);
    let own = facts.starts.iter().map(|own| {
        let to = own.to.as_ref().and_then(|to| to.member.as_deref());
        format!("{} -> {}", own.label, to.unwrap_or("?"))
    });
    let mut own: Vec<String> = own.collect();
    own.sort();
    own
}

/// The steps, with `~` for one that is not sure.
fn steps(files: &[(&str, &str)]) -> Vec<String> {
    let (facts, _) = facts(files);
    let name = |stop: &ikarita_model::Stop| stop.member.clone().unwrap_or(stop.path.clone());
    let own = facts.steps.iter().map(|own| {
        let sign = if own.sure { "" } else { "~" };
        format!("{} > {sign}{}", name(&own.from), name(&own.to))
    });
    own.collect()
}

/// The tables, with `~` for one that is not sure.
fn tables(files: &[(&str, &str)]) -> Vec<String> {
    let (facts, _) = facts(files);
    let mut own: Vec<String> = facts
        .tables
        .iter()
        .map(|own| {
            let word = match own.access {
                TableAccess::Read => "read",
                TableAccess::Write => "write",
            };
            let sign = if own.sure { "" } else { "~" };
            format!("{word} {sign}{}", own.table)
        })
        .collect();
    own.sort();
    own.dedup();
    own
}
