//! The rules of the map data that a program can check on the data alone
//! (02a, 02b, 02c): the order of each list, the fields that are never
//! null or empty, the tree of parts, the relations and the form of each
//! path and line. The reader of the map data refuses data that breaks
//! one of them.

use std::collections::{HashMap, HashSet};
use std::fmt;

use crate::map::{FORMAT, Map, Part, Place, Relation};
use crate::path::is_relative_path;
use crate::stable_name::StableName;
use crate::values::Role;

/// The first rule of the model that the map data breaks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MapProblem(String);

impl fmt::Display for MapProblem {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for MapProblem {}

/// Gives a `MapProblem` with the message when the condition is false.
macro_rules! ensure {
    ($condition:expr, $($message:tt)+) => {
        if !$condition {
            return Err(MapProblem(format!($($message)+)));
        }
    };
}

// After the macro, so that the module can use it.
mod part;

use part::check_part;

/// True when each item is less than the next: sorted, with no two equal.
fn strictly_sorted<T: Ord>(list: &[T]) -> bool {
    list.windows(2).all(|pair| pair[0] < pair[1])
}

fn check_place(place: &Place, owner: &str) -> Result<(), MapProblem> {
    ensure!(
        is_relative_path(&place.path),
        "{owner}: the path {:?} is not a path of the repository",
        place.path
    );
    ensure!(place.line != Some(0), "{owner}: a line is 0");
    Ok(())
}

impl Map {
    /// Checks the rules of the model that the map data alone can show.
    ///
    /// # Errors
    ///
    /// The first rule that the map data breaks.
    pub fn check(&self) -> Result<(), MapProblem> {
        ensure!(
            self.format == FORMAT,
            "the format is {}, not {FORMAT}",
            self.format
        );
        let names: Vec<&StableName> = self.parts.iter().map(|part| &part.name).collect();
        if let Some(pair) = names.windows(2).find(|pair| pair[0] >= pair[1]) {
            return Err(MapProblem(format!(
                "the parts are not sorted by name with no duplicate at {}",
                pair[1]
            )));
        }
        let parts: HashMap<&StableName, &Part> =
            self.parts.iter().map(|part| (&part.name, part)).collect();
        let mut owners: HashMap<&str, &StableName> = HashMap::new();
        for part in &self.parts {
            check_part(part, &parts)?;
            for file in &part.files {
                if let Some(owner) = owners.insert(file, &part.name) {
                    return Err(MapProblem(format!(
                        "the file {file} belongs to {owner} and to {}",
                        part.name
                    )));
                }
            }
        }
        let pairs: Vec<(&StableName, &StableName)> = self
            .relations
            .iter()
            .map(|relation| (&relation.from, &relation.to))
            .collect();
        ensure!(
            strictly_sorted(&pairs),
            "the relations are not sorted by from and to with no duplicate"
        );
        for relation in &self.relations {
            check_relation(relation, &parts)?;
        }
        ensure!(!self.not_looked_for.is_empty(), "notLookedFor is empty");
        ensure!(
            strictly_sorted(&self.not_looked_for),
            "notLookedFor is not sorted with no duplicate"
        );
        for entry in &self.not_looked_for {
            ensure!(
                !entry.text.is_empty(),
                "an entry of notLookedFor has no text"
            );
            if let Some(place) = &entry.place {
                check_place(place, &entry.text)?;
            }
        }
        ensure!(
            strictly_sorted(&self.left_out),
            "leftOut is not sorted with no duplicate"
        );
        let mut reasons = HashSet::new();
        for item in &self.left_out {
            let app = parts
                .get(&item.app)
                .is_some_and(|part| part.role == Role::App);
            ensure!(app, "leftOut names {}, which is not an app", item.app);
            ensure!(item.files > 0, "leftOut of {} has no file", item.app);
            ensure!(
                reasons.insert((&item.app, item.reason)),
                "leftOut has two items of {} with one reason",
                item.app
            );
        }
        ensure!(
            strictly_sorted(&self.not_read),
            "notRead is not sorted with no duplicate"
        );
        let mut languages = HashSet::new();
        for item in &self.not_read {
            ensure!(
                !item.language.is_empty(),
                "an item of notRead has no language"
            );
            ensure!(item.files > 0, "notRead of {} has no file", item.language);
            ensure!(
                languages.insert(&item.language),
                "notRead has two items of {}",
                item.language
            );
        }
        Ok(())
    }
}

/// The parts that contain `part`, from its parent up. Stops after as many
/// steps as there are parts, so that a cycle cannot loop.
fn containers<'a>(
    part: &'a Part,
    parts: &'a HashMap<&StableName, &Part>,
) -> impl Iterator<Item = &'a StableName> {
    let mut next = part.parent.as_ref();
    std::iter::from_fn(move || {
        let current = next?;
        next = parts.get(current).and_then(|parent| parent.parent.as_ref());
        Some(current)
    })
    .take(parts.len() + 1)
}

fn check_relation(
    relation: &Relation,
    parts: &HashMap<&StableName, &Part>,
) -> Result<(), MapProblem> {
    let (from, to) = (&relation.from, &relation.to);
    let (Some(from_part), Some(to_part)) = (parts.get(from), parts.get(to)) else {
        return Err(MapProblem(format!(
            "the relation {from} -> {to} names a part that is not in parts"
        )));
    };
    ensure!(from != to, "the relation {from} -> {to} is to itself");
    let related = containers(from_part, parts).any(|name| name == to)
        || containers(to_part, parts).any(|name| name == from);
    ensure!(
        !related,
        "the relation {from} -> {to} is to a container or to a part inside"
    );
    ensure!(
        !relation.found.is_empty(),
        "the relation {from} -> {to} has no found"
    );
    ensure!(
        strictly_sorted(&relation.found),
        "the found of {from} -> {to} is not sorted with no duplicate"
    );
    ensure!(
        relation.exact == Relation::exact_from_found(&relation.found),
        "the relation {from} -> {to} has a wrong exact"
    );
    let mut triples = HashSet::new();
    for found in &relation.found {
        ensure!(
            triples.insert((found.fact, &found.place.path, &found.name)),
            "the relation {from} -> {to} has two items of found with the same fact, file and name"
        );
        check_place(&found.place, from.as_str())?;
        let named = found.name.as_ref().is_some_and(|name| !name.is_empty());
        let binding = found.fact.has_name();
        ensure!(
            named == binding && (binding || found.name.is_none()),
            "the relation {from} -> {to}: only the facts binding, served-folder, served-folder-above, package, consumes, runs, address, calls, constant and reads-folder have a name"
        );
    }
    Ok(())
}

#[cfg(test)]
mod folder_tests;
#[cfg(test)]
mod tests;
