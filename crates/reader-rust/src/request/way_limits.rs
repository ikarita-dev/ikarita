//! What the way of an address of a Rust app does not follow (35a): the card of each address says it, also when the map found no gap.

use std::collections::BTreeSet;

use ikarita_model::WayLimits;

use super::followed;
use super::words::BUILDERS;
use crate::crates::Crate;

/// The limits of each Rust app; the first ones hide the most.
const LIMITS: [&str; 7] = [
    "a layer around the code of an address: sign-in, sessions, limits",
    "jobs that this code puts in a queue, and events",
    "a method, when the code does not write the type of its value",
    "a function that a page calls, and the page of an error",
    "a table that no CREATE TABLE of the repository makes",
    "rows that the database changes: a trigger, a view, ON DELETE",
    "a service that a library or a setting names: its card names the files",
];

/// The limits, with the names of the libraries of this repository whose
/// queries have no text in the code.
pub(super) fn way_limits(crates: &[Crate]) -> WayLimits {
    let all = crates.iter().zip(followed(crates));
    let all = all.filter(|(_, followed)| *followed);
    let used: BTreeSet<&str> = all
        .flat_map(|(item, _)| {
            let names = BUILDERS.into_iter();
            names.filter(|name| item.normal.contains(*name))
        })
        .collect();
    let queries = if used.is_empty() {
        "queries that a library writes: the map reads the text of SQL".to_owned()
    } else {
        let used: Vec<&str> = used.iter().copied().collect();
        let used = used.join(" and ");
        format!("the queries of {used}, which this app uses: the map reads only the text of SQL")
    };
    let limits = LIMITS.into_iter().map(str::to_owned);
    WayLimits {
        left_out: [queries].into_iter().chain(limits).collect(),
        builders: used.into_iter().map(str::to_owned).collect(),
        start: None,
        nearest: false,
    }
}

#[cfg(test)]
mod tests {
    use super::way_limits;
    use crate::uses::tests::a_crate;

    #[test]
    fn the_limits_name_a_library_that_writes_the_queries() {
        let plain = way_limits(&[a_crate("app", Vec::new(), &["axum", "sqlx"], &[])]);
        assert_eq!(plain.left_out.len(), 8);
        assert!(plain.builders.is_empty());
        assert!(plain.left_out[0].starts_with("queries that a library writes"));
        let with = way_limits(&[a_crate("app", Vec::new(), &["axum", "diesel"], &[])]);
        assert!(with.left_out[0].starts_with("the queries of diesel, which this app uses"));
        assert_eq!(with.left_out[1..], plain.left_out[1..]);
        assert_eq!(with.builders, ["diesel"]);
    }
}
