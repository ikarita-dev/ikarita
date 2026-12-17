//! The relations of the Go reader (05b, "Relations"): the import table,
//! one fact `go-import` for each pair and file with the lowest line, and
//! the imports of an ambiguous path.

use std::collections::{BTreeMap, HashMap};

use ikarita_model::{FactKind, NotLookedFor, Place, StableName, UsesFact, UsesTarget};

use crate::package::ReadPackage;

/// The text of the entry for an import of an ambiguous path (05c).
pub(crate) const AMBIGUOUS: &str =
    "Go imports of a path that two Go modules of the repository give";

/// The facts `go-import` of all packages, and the entries for the imports
/// of an ambiguous path.
pub(crate) fn relations(packages: &[ReadPackage]) -> (Vec<UsesFact>, Vec<NotLookedFor>) {
    // The import table: `None` for a path that two packages give.
    let mut table: HashMap<&str, Option<&StableName>> = HashMap::new();
    for package in packages {
        table
            .entry(package.import_path.as_str())
            .and_modify(|name| *name = None)
            .or_insert(Some(&package.part.name));
    }
    let mut uses = Vec::new();
    let mut entries = Vec::new();
    for package in packages {
        let from = &package.part.name;
        for (path, file) in &package.content {
            let mut lowest: BTreeMap<&StableName, u32> = BTreeMap::new();
            for import in &file.imports {
                let Some(import_path) = import.path.as_deref() else {
                    continue;
                };
                if import_path == "C" {
                    continue;
                }
                match table.get(import_path) {
                    Some(Some(to)) if *to != from => {
                        let line = lowest.entry(to).or_insert(import.line);
                        *line = (*line).min(import.line);
                    }
                    Some(None) => entries.push(NotLookedFor {
                        text: AMBIGUOUS.to_owned(),
                        place: Some(Place::line(path, import.line)),
                    }),
                    _ => {}
                }
            }
            uses.extend(lowest.into_iter().map(|(to, line)| UsesFact {
                from: from.clone(),
                target: UsesTarget::Part(to.clone()),
                fact: FactKind::GoImport,
                name: None,
                place: Place::line(path, line),
            }));
        }
    }
    (uses, entries)
}

#[cfg(test)]
mod tests;
