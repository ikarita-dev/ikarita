//! The rows that Django removes or changes when a row goes: `on_delete`, the
//! tables between two models, and `GenericRelation`.

use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::TableAccess::{self, Read, Write};
use ikarita_model::{FunctionLines, Place, StepFact, Stop, TableFact};

use super::super::code::Code;
use super::models::{How, Models};

/// One relation that a removed row has.
struct Gone {
    at: FunctionLines,
    path: String,
    /// The model whose rows change, and how.
    to: usize,
    does: &'static [TableAccess],
    /// The rows of this model go too.
    is_removed: bool,
}

/// The relations that a removed row of a model has.
fn after(code: &Code<'_>, models: &Models<'_>, model: usize) -> Vec<Gone> {
    let mut found = Vec::new();
    let mut add = |(from, place): (usize, usize), to: usize, does, is_removed| {
        let own = &models.all[from].relations[place];
        let holder = &models.all[from];
        let path = code.paths[holder.file];
        // A field of a base in another file has the line of the class.
        let line = if own.class.file == holder.file {
            own.line
        } else {
            holder.line
        };
        let name = format!("{}.{}", models.name(from), own.name);
        found.push(Gone {
            at: FunctionLines {
                at: Stop::member(path, &format!("{name} on delete")),
                name,
                first: line,
                last: line,
            },
            path: path.to_owned(),
            to,
            does,
            is_removed,
        });
    };
    let between = |at: Option<usize>| at.filter(|at| models.is_between(*at));
    // A relation of a package has no place in the code.
    for own in models.line(model) {
        for back in &models.all[own].pointed {
            let relation = &models.all[back.0].relations[back.1];
            if models.all[back.0].class.is_none() {
                continue;
            }
            if relation.how == How::Both {
                if let Some(to) = between(relation.between) {
                    add(*back, to, &[Write], false);
                }
                continue;
            }
            match relation.on_delete.as_str() {
                "CASCADE" => add(*back, back.0, &[Read, Write], true),
                "SET" | "SET_DEFAULT" | "SET_NULL" => add(*back, back.0, &[Write], false),
                "PROTECT" | "RESTRICT" => add(*back, back.0, &[Read], false),
                _ => {}
            }
        }
        if models.all[own].class.is_none() {
            continue;
        }
        for (place, relation) in models.all[own].relations.iter().enumerate() {
            match relation.how {
                How::Both => {
                    if let Some(to) = between(relation.between) {
                        add((own, place), to, &[Write], false);
                    }
                }
                How::Generic => add((own, place), relation.to, &[Read, Write], true),
                How::Key | How::One => {}
            }
        }
    }
    found
}

/// Each relation of a removed row as a step of its own: its line is the only
/// one that says why a request changes the table.
pub(super) fn gone(
    code: &Code<'_>,
    models: &Models<'_>,
    first: BTreeMap<usize, BTreeSet<Stop>>,
    steps: &mut BTreeSet<StepFact>,
    tables: &mut BTreeSet<TableFact>,
) -> Vec<FunctionLines> {
    let mut lines = BTreeMap::new();
    let mut front: Vec<(usize, Stop)> = first
        .into_iter()
        .flat_map(|(own, from)| from.into_iter().map(move |from| (own, from)))
        .collect();
    while let Some((model, from)) = front.pop() {
        for own in after(code, models, model) {
            let stop = own.at.at.clone();
            steps.insert(StepFact {
                from: from.clone(),
                to: stop.clone(),
                sure: true,
            });
            let place = Place::line(&own.path, own.at.first);
            if lines.insert(stop.clone(), own.at).is_some() {
                continue;
            }
            for access in own.does {
                tables.extend(models.tables(own.to).map(|table| TableFact {
                    from: stop.clone(),
                    table: table.to_owned(),
                    access: *access,
                    sure: true,
                    place: place.clone(),
                }));
            }
            if own.is_removed {
                front.push((own.to, stop));
            }
        }
    }
    lines.into_values().collect()
}
