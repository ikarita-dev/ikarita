//! The check of the facts of each reader (03a, "The core checks the
//! facts"; 07a). A failure is a defect of the reader: the tool stops with
//! an internal error that names the reader.

use std::collections::{HashMap, HashSet};

use ikarita_model::{
    FactKind, Facts, Kind, PartFact, Place, ReaderId, StableName, Tree, UsesFact, UsesTarget,
};

use crate::error::{CoreError, defect};
use crate::run::ReaderFacts;

/// Checks the facts of each reader against the tree.
///
/// # Errors
///
/// `Internal` for the first defect, in reader order.
pub(crate) fn check_facts(tree: &Tree, all: &[ReaderFacts]) -> Result<(), CoreError> {
    let files: HashSet<&str> = tree.files.iter().map(String::as_str).collect();
    let mut givers: HashMap<&StableName, ReaderId> = HashMap::new();
    for ReaderFacts { reader, facts } in all {
        let reader = *reader;
        for part in &facts.parts {
            if let Some(first) = givers.insert(&part.name, reader) {
                let name = &part.name;
                let message = if first == reader {
                    format!("the stable name {name} two times")
                } else {
                    format!("the stable name {name}, which the reader {first} also gives")
                };
                return Err(defect(reader, message));
            }
        }
        let paths = Paths {
            reader,
            files: &files,
        };
        check_reader(reader, facts, &paths)?;
    }
    Ok(())
}

fn check_reader(reader: ReaderId, facts: &Facts, paths: &Paths) -> Result<(), CoreError> {
    let parts: HashMap<&StableName, &PartFact> =
        facts.parts.iter().map(|part| (&part.name, part)).collect();
    for part in &facts.parts {
        check_part(reader, part, &parts, paths)?;
    }
    for fact in &facts.uses {
        check_uses(reader, fact, &parts)?;
        paths.place(&fact.place, &|| format!("a use from {}", fact.from))?;
    }
    for path in &facts.not_owned {
        paths.file(path, &|| "notOwned".to_owned())?;
    }
    for entry in &facts.not_looked_for {
        if let Some(place) = &entry.place {
            paths.place(place, &|| {
                format!("the entry {:?} of notLookedFor", entry.text)
            })?;
        }
    }
    Ok(())
}

fn check_part(
    reader: ReaderId,
    part: &PartFact,
    parts: &HashMap<&StableName, &PartFact>,
    paths: &Paths,
) -> Result<(), CoreError> {
    let name = &part.name;
    let kind = part.kind;
    if kind.reader() != reader {
        return Err(defect(
            reader,
            format!("the part {name} of the kind {kind}, which is not a kind of this reader"),
        ));
    }
    if let Some(parent) = &part.parent {
        match parts.get(parent) {
            None => {
                return Err(defect(
                    reader,
                    format!("the part {name} with the parent {parent}, which is not a part"),
                ));
            }
            Some(container) if !container.kind.can_contain(kind) => {
                return Err(defect(
                    reader,
                    format!(
                        "the part {name} with the parent {parent}, a {} that cannot contain a {kind}",
                        container.kind
                    ),
                ));
            }
            Some(_) => {}
        }
    }
    let inside_a_file = kind == Kind::Module && part.code.line.is_some();
    if part.span.is_some() && !inside_a_file {
        return Err(defect(
            reader,
            format!("a span on the part {name}, which is not a module written inside a file"),
        ));
    }
    for shared in &part.shared_names {
        match kind.store_kind() {
            None => {
                return Err(defect(
                    reader,
                    format!("a shared name on the part {name}, which is not a data store"),
                ));
            }
            Some(store) if store != shared.kind => {
                return Err(defect(
                    reader,
                    format!(
                        "a shared name of the kind {} on the part {name} of the kind {kind}",
                        shared.kind
                    ),
                ));
            }
            Some(_) => {}
        }
        paths.place(&shared.place, &|| format!("a shared name of {name}"))?;
    }
    check_part_paths(part, paths)
}

fn check_part_paths(part: &PartFact, paths: &Paths) -> Result<(), CoreError> {
    let owner = || format!("the part {}", part.name);
    paths.place(&part.code, &owner)?;
    if let Some(span) = &part.span {
        paths.file(&span.path, &owner)?;
    }
    for path in &part.own_files {
        paths.file(path, &owner)?;
    }
    for text in [&part.doc_comment, &part.cargo_description]
        .into_iter()
        .flatten()
    {
        paths.place(&text.place, &owner)?;
    }
    for entry in &part.entry_points {
        paths.place(&entry.place, &owner)?;
    }
    for page in &part.pages {
        paths.place(&page.place, &owner)?;
    }
    Ok(())
}

/// The `from` and `to` of a use are parts of the reader, and the reader
/// can give its fact: `cargo-dependency`, `use-line` and `path` only the
/// Rust reader, `go-import` only the Go reader, `binding` exactly with
/// `toName`.
fn check_uses(
    reader: ReaderId,
    fact: &UsesFact,
    parts: &HashMap<&StableName, &PartFact>,
) -> Result<(), CoreError> {
    let from = &fact.from;
    if !parts.contains_key(from) {
        return Err(defect(
            reader,
            format!("a use from {from}, which is not a part"),
        ));
    }
    if let UsesTarget::Part(to) = &fact.target
        && !parts.contains_key(to)
    {
        return Err(defect(
            reader,
            format!("a use from {from} to {to}, which is not a part"),
        ));
    }
    let shared = matches!(fact.target, UsesTarget::Shared(_));
    let allowed = match fact.fact {
        FactKind::CargoDependency | FactKind::UseLine | FactKind::Path => {
            reader == ReaderId::Rust && !shared
        }
        FactKind::GoImport => reader == ReaderId::Go && !shared,
        FactKind::Binding => shared,
    };
    if allowed {
        Ok(())
    } else {
        let target = if shared { "toName" } else { "to" };
        Err(defect(
            reader,
            format!(
                "a use from {from} with the fact {} and {target}, which this reader cannot give",
                fact.fact
            ),
        ))
    }
}

/// The check that each path of the facts is in the list of files.
struct Paths<'a> {
    reader: ReaderId,
    files: &'a HashSet<&'a str>,
}

impl Paths<'_> {
    /// `owner` makes the text of the message only when the check fails.
    fn file(&self, path: &str, owner: &dyn Fn() -> String) -> Result<(), CoreError> {
        if self.files.contains(path) {
            Ok(())
        } else {
            Err(defect(
                self.reader,
                format!(
                    "the path {path} in {}, which is not in the list of files",
                    owner()
                ),
            ))
        }
    }

    fn place(&self, place: &Place, owner: &dyn Fn() -> String) -> Result<(), CoreError> {
        self.file(&place.path, owner)
    }
}

#[cfg(test)]
mod tests;
