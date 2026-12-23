use std::collections::{BTreeMap, BTreeSet, HashMap};

use ikarita_model::{FactKind, NotLookedFor, Place, ReaderError, StableName, UsesFact, UsesTarget};

use crate::apps::PyFiles;
use crate::entries::{NOT_HELD, entry};
use crate::kinds::PYTHON_APP;
use crate::parts::{Parts, name};
use crate::paths::Repo;
use crate::resolve::{Modules, Search};
use crate::run::{Run, links, packages};
use crate::strings::Strings;

/// The lines between the parts, and what goes with them.
#[derive(Default)]
pub(crate) struct Lines {
    pub uses: Vec<UsesFact>,
    pub entries: Vec<NotLookedFor>,
}

/// The lowest line of each relation of one fact, with the name of its item.
type Lowest = BTreeMap<(StableName, StableName, FactKind), (Place, Option<String>)>;

/// Adds one relation. A part has no relation with itself, and none with a
/// folder that contains it (D132).
fn add(
    lowest: &mut Lowest,
    parents: &HashMap<&StableName, &StableName>,
    fact: FactKind,
    ends: (&StableName, &StableName),
    place: Place,
    name: Option<String>,
) {
    let (from, to) = ends;
    let mut above = Some(from);
    while let Some(part) = above {
        if part == to {
            return;
        }
        above = parents.get(part).copied();
    }
    let item = lowest
        .entry((from.clone(), to.clone(), fact))
        .or_insert_with(|| (place.clone(), name.clone()));
    if place < item.0 {
        *item = (place, name);
    }
}

/// The lines of the kept files (32c). `kept` holds the kept files of each
/// App.
pub(crate) fn lines(
    repo: &Repo<'_>,
    run: &Run,
    kept: &[Vec<&str>],
    files: &PyFiles,
    parts: &Parts,
) -> Result<Lines, ReaderError> {
    let modules = Modules::new(repo, &run.apps, packages(&run.apps));
    let search = Search::new(&modules, files);
    let parents: HashMap<&StableName, &StableName> = parts
        .list
        .iter()
        .filter_map(|part| Some((&part.name, part.parent.as_ref()?)))
        .collect();
    let mut lines = Lines::default();
    let mut lowest = Lowest::new();
    for (at, mine) in kept.iter().enumerate() {
        let strings = Strings::new(run, at, mine, parts, &search);
        let mut missing: BTreeSet<String> = BTreeSet::new();
        for path in mine {
            let (Some(file), Some(from)) = (files.code(path), parts.of_file.get(*path)) else {
                continue;
            };
            // The imports of a quiet `__init__.py` only repeat names (D615).
            if crate::run::is_quiet(files, path) {
                continue;
            }
            for import in &file.imports {
                let found = search.import(at, path, import);
                let place = Place::line(path, import.line);
                if found.missing {
                    let dots = ".".repeat(usize::try_from(import.level).unwrap_or(0));
                    if missing.insert(format!("{dots}{}", import.module)) {
                        lines.entries.push(entry(NOT_HELD, Some(place.clone())));
                    }
                }
                for reached in found.files {
                    let Some(to) = parts.of_file.get(&reached.path) else {
                        continue;
                    };
                    let (fact, item) = if reached.exact {
                        (FactKind::Import, None)
                    } else {
                        let item = format!("import {}", import.module);
                        (FactKind::Constant, Some(item))
                    };
                    add(&mut lowest, &parents, fact, (from, to), place.clone(), item);
                }
            }
            for found in strings.of_file(path, file) {
                if let Some(to) = parts.of_file.get(&found.path) {
                    let place = Place::line(path, found.line);
                    let item = Some(found.written);
                    add(
                        &mut lowest,
                        &parents,
                        FactKind::Constant,
                        (from, to),
                        place,
                        item,
                    );
                }
            }
        }
    }
    for (at, links) in links(&run.apps).into_iter().enumerate() {
        let from = name(&PYTHON_APP, &run.apps.list[at].folder)?;
        for (to, path, line) in links {
            let to = name(&PYTHON_APP, &run.apps.list[to].folder)?;
            let place = Place::line(&path, line);
            let fact = FactKind::PackageDependency;
            add(&mut lowest, &parents, fact, (&from, &to), place, None);
        }
    }
    lines.uses = lowest
        .into_iter()
        .map(|((from, to, fact), (place, name))| UsesFact {
            from,
            target: UsesTarget::Part(to),
            fact,
            name,
            place,
        })
        .collect();
    Ok(lines)
}

#[cfg(test)]
mod tests;
