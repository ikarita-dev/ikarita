//! The rules of the map data that a program can check on the data alone
//! (02a, 02b, 02c): the order of each list, the fields that are never
//! null or empty, the tree of parts, the relations and the form of each
//! path and line. The reader of the map data refuses data that breaks
//! one of them.

use std::collections::HashMap;
use std::fmt;

use crate::map::{Description, FORMAT, Map, Part, Place, Relation, Span, Text};
use crate::path::is_relative_path;
use crate::stable_name::StableName;
use crate::values::{FactKind, Kind, Output};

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

fn check_part(part: &Part, parts: &HashMap<&StableName, &Part>) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(!name.as_str().is_empty(), "a part has an empty name");
    ensure!(!part.label.is_empty(), "{name}: the label is empty");
    match &part.parent {
        None => ensure!(
            part.kind.is_level_one(),
            "{name}: a {} needs a parent",
            part.kind
        ),
        Some(parent_name) => {
            let parent = parts.get(parent_name);
            ensure!(
                parent.is_some(),
                "{name}: the parent {parent_name} is not a part"
            );
            let can_contain = parent.is_some_and(|parent| parent.kind.can_contain(part.kind));
            ensure!(
                can_contain,
                "{name}: the parent {parent_name} cannot contain it"
            );
            let depth = containers(part, parts).count();
            ensure!(depth <= parts.len(), "{name}: the parents make a cycle");
        }
    }
    check_outputs(part)?;
    if let Some(description) = &part.description {
        check_description(part, description)?;
    }
    let store = part.kind.is_data_store();
    ensure!(
        store || part.facts.is_empty(),
        "{name}: a code part has facts"
    );
    ensure!(
        strictly_sorted(&part.facts),
        "{name}: the facts are not sorted"
    );
    let tagged = matches!(part.kind, Kind::Crate | Kind::GoPackage);
    ensure!(
        tagged || part.tags.is_empty(),
        "{name}: a {} has tags",
        part.kind
    );
    ensure!(
        strictly_sorted(&part.tags),
        "{name}: the tags are not sorted"
    );
    ensure!(
        part.tags.iter().all(|tag| !tag.is_empty()),
        "{name}: a tag is empty"
    );
    ensure!(
        strictly_sorted(&part.entry_points),
        "{name}: the entry points are not sorted"
    );
    for entry in &part.entry_points {
        check_place(&entry.place, name.as_str())?;
    }
    ensure!(
        strictly_sorted(&part.pages),
        "{name}: the pages are not sorted"
    );
    for page in &part.pages {
        check_place(&page.place, name.as_str())?;
    }
    check_place(&part.code, name.as_str())?;
    if let Some(span) = &part.span {
        check_span(part, span)?;
    }
    ensure!(
        strictly_sorted(&part.files),
        "{name}: the files are not sorted"
    );
    ensure!(
        !store || part.files.is_empty(),
        "{name}: a data store has files"
    );
    for file in &part.files {
        ensure!(
            is_relative_path(file),
            "{name}: the file {file:?} is not a path of the repository"
        );
    }
    Ok(())
}

fn check_outputs(part: &Part) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        strictly_sorted(&part.outputs),
        "{name}: the outputs are not sorted"
    );
    let outputs = part.outputs.as_slice();
    let valid = match part.kind {
        Kind::Crate => !outputs.is_empty(),
        Kind::GoPackage => matches!(outputs, [Output::Library] | [Output::Binary]),
        _ => outputs.is_empty(),
    };
    ensure!(valid, "{name}: a {} cannot have these outputs", part.kind);
    Ok(())
}

fn check_description(part: &Part, description: &Description) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        !part.kind.is_data_store(),
        "{name}: a data store has a description"
    );
    ensure!(
        !description.summary.is_empty(),
        "{name}: the summary is empty"
    );
    ensure!(
        description.doc_comment.is_some() || description.cargo_description.is_some(),
        "{name}: a description has no text"
    );
    ensure!(
        part.kind == Kind::Crate || description.cargo_description.is_none(),
        "{name}: only a crate has a description in Cargo.toml"
    );
    for text in [&description.doc_comment, &description.cargo_description]
        .into_iter()
        .flatten()
    {
        check_text(name, text)?;
    }
    Ok(())
}

fn check_text(name: &StableName, text: &Text) -> Result<(), MapProblem> {
    ensure!(
        !text.text.is_empty(),
        "{name}: a text of the description is empty"
    );
    check_place(&text.place, name.as_str())?;
    ensure!(
        text.last_line >= text.place.line.unwrap_or(1),
        "{name}: a text ends before its first line"
    );
    Ok(())
}

fn check_span(part: &Part, span: &Span) -> Result<(), MapProblem> {
    let name = &part.name;
    ensure!(
        part.kind == Kind::Module,
        "{name}: only a module has a span"
    );
    ensure!(
        is_relative_path(&span.path),
        "{name}: the span has a bad path"
    );
    ensure!(
        span.first_line >= 1 && span.first_line <= span.last_line,
        "{name}: the lines of the span are not in order"
    );
    ensure!(
        part.files.is_empty(),
        "{name}: a module with a span has files"
    );
    Ok(())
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
    for found in &relation.found {
        check_place(&found.place, from.as_str())?;
        let named = found.name.as_ref().is_some_and(|name| !name.is_empty());
        let binding = found.fact == FactKind::Binding;
        ensure!(
            named == binding && (binding || found.name.is_none()),
            "the relation {from} -> {to}: only the fact binding has a name"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests;
