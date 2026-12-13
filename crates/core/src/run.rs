//! The run of the readers (07a, "The run"): which readers recognise the
//! files, their run at the same time, and their errors.

use ikarita_model::{CommandRunner, Facts, Reader, ReaderId, Tree};

use crate::error::CoreError;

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
/// that stopped with a panic).
pub fn run_readers(
    tree: &Tree,
    readers: &[&dyn Reader],
    runner: &dyn CommandRunner,
) -> Result<Vec<ReaderFacts>, CoreError> {
    let mut ordered: Vec<&dyn Reader> = readers.to_vec();
    ordered.sort_by_key(|reader| reader.id());
    let recognising: Vec<&dyn Reader> = ordered
        .into_iter()
        .filter(|reader| reader.recognises(&tree.files))
        .collect();
    if recognising.is_empty() {
        return Err(CoreError::NothingToMap);
    }
    let results = std::thread::scope(|scope| {
        let handles: Vec<_> = recognising
            .iter()
            .map(|reader| (reader.id(), scope.spawn(move || reader.read(tree, runner))))
            .collect();
        handles
            .into_iter()
            .map(|(id, handle)| (id, handle.join()))
            .collect::<Vec<_>>()
    });
    let mut all = Vec::with_capacity(results.len());
    for (reader, result) in results {
        match result {
            Ok(Ok(facts)) => all.push(ReaderFacts { reader, facts }),
            Ok(Err(error)) => return Err(CoreError::Reader { reader, error }),
            Err(_) => {
                return Err(CoreError::Internal {
                    message: format!("the reader {reader} stopped with a panic"),
                });
            }
        }
    }
    Ok(all)
}

#[cfg(test)]
mod tests;
