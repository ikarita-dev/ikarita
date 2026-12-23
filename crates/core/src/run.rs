//! The run of the readers (07a, "The run"): which readers recognise the
//! files, their run at the same time, and their errors.

use std::panic::{AssertUnwindSafe, catch_unwind};

use ikarita_model::{CommandRunner, Facts, PartKind, Reader, ReaderId, Tree};

use crate::error::{CoreError, defect};

/// The facts of one reader that ran.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReaderFacts {
    pub reader: ReaderId,
    pub facts: Facts,
}

/// Runs each reader that recognises files of the tree, each on its own
/// thread, with the same tree and the same runner, and waits until each
/// has finished. Gives the facts in reader order.
///
/// # Errors
///
/// `NothingToMap` when no reader recognises a file; else the error of the
/// first reader in reader order that gave one (`Internal` for a reader
/// that stopped with a panic, or that gave a kind that it does not declare).
pub fn run_readers(
    tree: &Tree,
    readers: &[&dyn Reader],
    runner: &dyn CommandRunner,
) -> Result<Vec<ReaderFacts>, CoreError> {
    let mut ordered: Vec<&dyn Reader> = readers.to_vec();
    ordered.sort_by_key(|reader| reader.id());
    let mut recognising: Vec<&dyn Reader> = Vec::new();
    for reader in ordered {
        let answer = catch_unwind(AssertUnwindSafe(|| reader.recognises(&tree.files)));
        match answer {
            Ok(true) => recognising.push(reader),
            Ok(false) => {}
            Err(_) => return Err(panicked(reader.id())),
        }
    }
    if recognising.is_empty() {
        return Err(CoreError::NothingToMap);
    }
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = recognising
            .iter()
            .map(|reader| {
                let read = move || catch_unwind(AssertUnwindSafe(|| reader.read(tree, runner)));
                (*reader, scope.spawn(read))
            })
            .collect();
        handles
            .into_iter()
            .map(|(reader, handle)| (reader, handle.join().ok().and_then(Result::ok)))
            .collect::<Vec<_>>()
    });
    let mut all = Vec::with_capacity(results.len());
    for (reader, result) in results {
        let (reader, kinds) = (reader.id(), reader.kinds());
        match result {
            Some(Ok(facts)) => {
                check_kinds(reader, kinds, &facts)?;
                all.push(ReaderFacts { reader, facts });
            }
            Some(Err(error)) => return Err(CoreError::Reader { reader, error }),
            None => return Err(panicked(reader)),
        }
    }
    // A reader can recognise a file and find nothing, for example the
    // TypeScript and JavaScript reader in a repository whose only
    // `package.json` holds a linter (19d, need 12; D236). A reader that
    // gives an entry still makes a map, as before.
    let nothing = all
        .iter()
        .all(|facts| facts.facts.parts.is_empty() && facts.facts.not_looked_for.is_empty());
    if nothing {
        return Err(CoreError::NothingToMap);
    }
    Ok(all)
}

/// Checks that each part has a kind that its reader declares, with the
/// role and the form of that kind, and not the kind `dir`, `service` or
/// `database` (03a, "The core checks the facts"; 21a).
fn check_kinds(reader: ReaderId, kinds: &[PartKind], facts: &Facts) -> Result<(), CoreError> {
    for part in &facts.parts {
        let declared = kinds.iter().any(|kind| {
            kind.value == part.kind.as_str() && kind.role == part.role && kind.form == part.form
        });
        // `dir:` names a folder of the map (20a, D251): no part has it.
        let folder = part.kind.as_str() == "dir" || crate::levels::is_folder(&part.name);
        if folder {
            return Err(defect(
                reader,
                format!(
                    "the part {} with the kind dir, which names a folder",
                    part.name
                ),
            ));
        }
        // The kinds of the catalog join, of the address join and of the
        // folders that the code reads belong to the core (21a, 22a, 28a).
        if crate::services::KINDS.contains(&part.kind.as_str())
            || part.kind.as_str() == crate::addresses::KIND
            || crate::folder_parts::is_content(part)
        {
            return Err(defect(
                reader,
                format!(
                    "the part {} with the kind {}, which belongs to a join of the core",
                    part.name, part.kind
                ),
            ));
        }
        if !declared {
            return Err(defect(
                reader,
                format!(
                    "the part {} of the kind {} with the role {}, which the reader does not declare",
                    part.name, part.kind, part.role
                ),
            ));
        }
    }
    Ok(())
}

/// The internal error of a reader that stopped with a panic. The panic
/// is caught, so the other readers and the tool go on to this error.
fn panicked(reader: ReaderId) -> CoreError {
    CoreError::Internal {
        message: format!("the reader {reader} stopped with a panic"),
    }
}

#[cfg(test)]
mod tests;
