//! The fixed entries of what the Rust reader did not look for (04d): the
//! entries of "a crate exists" and of "a crate uses X". The entries of
//! each case are given where the case is found.

use ikarita_model::NotLookedFor;

use crate::crates::Crate;

/// The entries when the reader found at least one crate.
const CRATE_EXISTS: [&str; 3] = [
    "Rust relations through a re-export, a glob import or a method call",
    "which Rust code a cfg condition or a feature turns off",
    "Rust code inside macro calls",
];

/// The entries when a crate has a normal dependency on the library.
const CRATE_USES: [(&str, &str); 4] = [
    (
        "axum",
        "Axum routes from .merge, .route_service, .nest_service and .fallback, and .nest prefixes across functions",
    ),
    ("worker", "routes of worker::Router"),
    ("clap", "clap commands made with the builder API"),
    ("tauri", "whether a Tauri command is registered"),
];

/// The fixed entries for these crates, with no place.
pub(crate) fn fixed_entries(crates: &[Crate]) -> Vec<NotLookedFor> {
    if crates.is_empty() {
        return Vec::new();
    }
    let used = CRATE_USES
        .iter()
        .filter(|(library, _)| crates.iter().any(|item| item.normal.contains(*library)))
        .map(|(_, text)| *text);
    CRATE_EXISTS
        .iter()
        .copied()
        .chain(used)
        .map(|text| NotLookedFor {
            text: text.to_owned(),
            place: None,
        })
        .collect()
}

#[cfg(test)]
mod tests;
