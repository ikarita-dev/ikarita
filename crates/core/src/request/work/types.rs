//! The code that only names a type or an error of a library (33i).

use std::collections::BTreeSet;

use ikarita_model::{FactKind, Found};

use crate::run::ReaderFacts;

/// True when the code of this place only names a type or an error of a
/// library: it asks nothing. `types` has these lines.
pub(crate) fn names_type(types: &BTreeSet<(String, Option<u32>)>, found: &Found) -> bool {
    let place = || (found.place.path.clone(), found.place.line);
    found.fact == FactKind::Package && types.contains(&place())
}

/// The lines of these facts that only name a type.
pub(crate) fn type_lines(facts: &ReaderFacts) -> BTreeSet<(String, Option<u32>)> {
    let types = facts.facts.only_types.iter();
    types.map(|own| (own.path.clone(), own.line)).collect()
}
