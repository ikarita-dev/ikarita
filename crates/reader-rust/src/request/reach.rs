//! What a request can reach from its handler (33d): the functions, and
//! the tables and the templates of each one.

use std::collections::BTreeSet;

use ikarita_model::{OpenQuery, Place, StepFact, Stop, TableFact};

use super::follow::{Answer, Follower, Value};
use super::functions::functions;
use super::words::EXTRACTORS;
use super::{OPEN_TABLE, RequestFacts, entry, stop};

/// Follows the handlers to each function that a request can reach, and
/// gives each one that makes a value of a type with a template.
pub(super) fn reach(
    follower: &Follower<'_>,
    handlers: Vec<Answer>,
    facts: &mut RequestFacts,
) -> BTreeSet<(usize, usize)> {
    let index = follower.index;
    let mut steps: BTreeSet<StepFact> = BTreeSet::new();
    let mut templates = BTreeSet::new();
    let mut tables = BTreeSet::new();
    let mut open: BTreeSet<OpenQuery> = BTreeSet::new();
    let mut asks = BTreeSet::new();
    let mut seen = vec![false; index.functions.len()];
    let mut front = Vec::new();
    for handler in handlers {
        for (own, sure) in around(follower, handler.function) {
            steps.insert(StepFact {
                from: stop(index, handler.function),
                to: stop(index, own),
                sure,
            });
            front.push(own);
        }
        front.push(handler.function);
    }
    while let Some(function) = front.pop() {
        if std::mem::replace(&mut seen[function], true) {
            continue;
        }
        let followed = follower.follow(function);
        let reached = &followed.1;
        let from = stop(index, function);
        for (to, sure) in &reached.functions {
            let step = StepFact {
                from: from.clone(),
                to: stop(index, *to),
                sure: *sure,
            };
            if step.from != step.to {
                steps.insert(step);
            }
            front.push(*to);
        }
        for ((named, place), sure) in &reached.tables {
            let Some((table, access)) = named else {
                open.insert(OpenQuery {
                    from: from.clone(),
                    place: place.clone(),
                });
                continue;
            };
            tables.insert(TableFact {
                from: from.clone(),
                table: table.clone(),
                access: *access,
                sure: *sure,
                place: place.clone(),
            });
        }
        for (table, place) in &reached.missing {
            let first = facts
                .missing
                .entry(table.clone())
                .or_insert_with(|| place.clone());
            if place < first {
                first.clone_from(place);
            }
        }
        let asked = reached.open.iter().map(|place| OpenQuery {
            from: from.clone(),
            place: place.clone(),
        });
        asks.extend(asked);
        steps.extend(reached.queries.iter().map(|path| StepFact {
            from: from.clone(),
            to: Stop::file(path),
            sure: true,
        }));
        templates.extend(reached.templates.iter().map(|ty| (function, *ty)));
    }
    facts.steps.extend(steps);
    facts.tables.extend(tables);
    let places: BTreeSet<Place> = open.iter().map(|own| own.place.clone()).collect();
    let entries = places.iter().map(|place| entry(OPEN_TABLE, place.clone()));
    facts.entries.extend(entries);
    let named = facts.tables.iter().map(|own| own.place.clone());
    let queries = places.iter().cloned().chain(named).collect();
    facts.functions.extend(functions(index, &seen, &queries));
    asks.extend(open);
    facts.open_queries.extend(asks);
    templates
}

/// The functions that axum runs around a handler: the ones that read its
/// parameters, and the one that makes the reply of its own type.
fn around(follower: &Follower<'_>, handler: usize) -> Vec<(usize, bool)> {
    let source = &follower.index.functions[handler];
    let followed = follower.follow(handler);
    let mut found = Vec::new();
    let mut add = |value: Option<&Value>, names: &[&str]| {
        let Some(Value::Type(ty)) = value else {
            return;
        };
        for name in names {
            let (own, sure) = follower.methods(*ty, name);
            found.extend(own.into_iter().map(|own| (own, sure)));
        }
    };
    for at in source.item.parameters.iter().flatten() {
        add(followed.0.get(*at as usize), &EXTRACTORS);
    }
    let reply = follower.typed(&source.item.result, source.module);
    add(Some(&reply), &["into_response"]);
    found
}
