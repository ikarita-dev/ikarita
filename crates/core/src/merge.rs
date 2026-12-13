//! The merge of the relations (07a, "The merge of the relations"; 02b,
//! D48): drop, group, `found`, `exact` and the order.

use std::collections::{BTreeMap, HashMap, HashSet};

use ikarita_model::{FactKind, Found, Place, Relation, StableName};

/// One fact "uses" after the join: it always has `to`, and the binding
/// name for the fact `binding`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Use {
    pub from: StableName,
    pub to: StableName,
    pub fact: FactKind,
    pub place: Place,
    pub name: Option<String>,
}

/// True when `outer` contains `inner`: `outer` is the parent of `inner`,
/// or of a part that contains it. Stops after as many steps as there are
/// parts, so that a cycle cannot loop.
fn contains(
    outer: &StableName,
    inner: &StableName,
    parents: &HashMap<StableName, Option<StableName>>,
) -> bool {
    let mut next = parents.get(inner).and_then(Option::as_ref);
    for _ in 0..=parents.len() {
        match next {
            None => return false,
            Some(parent) if parent == outer => return true,
            Some(parent) => next = parents.get(parent).and_then(Option::as_ref),
        }
    }
    false
}

/// The relations of the facts, sorted by `from`, then `to`.
pub(crate) fn merge(
    uses: Vec<Use>,
    parents: &HashMap<StableName, Option<StableName>>,
) -> Vec<Relation> {
    let mut pairs: BTreeMap<(StableName, StableName), Vec<Found>> = BTreeMap::new();
    for fact in uses {
        let dropped = fact.to == fact.from
            || contains(&fact.to, &fact.from, parents)
            || contains(&fact.from, &fact.to, parents);
        if dropped {
            continue;
        }
        pairs.entry((fact.from, fact.to)).or_default().push(Found {
            fact: fact.fact,
            place: fact.place,
            name: fact.name,
        });
    }
    pairs
        .into_iter()
        .map(|((from, to), mut found)| {
            // The order of `Found` is by fact, path, line (null first) and
            // name: the first item of each (fact, file, name) has the
            // lowest line.
            found.sort();
            let mut triples = HashSet::new();
            found.retain(|item| {
                triples.insert((item.fact, item.place.path.clone(), item.name.clone()))
            });
            Relation {
                from,
                to,
                exact: Relation::exact_from_found(&found),
                found,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests;
