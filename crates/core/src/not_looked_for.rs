//! What the map did not look for (07a; 02b, D46): the general entries,
//! the entries of each reader that ran and the entries of the core.

use ikarita_model::NotLookedFor;

use crate::run::ReaderFacts;

/// The general entries (02b; 21a; 22a; 28a; 33a). No reader gives them; they are always
/// present, also when a reader did not run. The guide of the site lists
/// each one (D186), and a test checks it.
pub const GENERAL: [&str; 12] = [
    "calls over the network with no fixed address or path in the code",
    "SQL tables",
    "the difference between a read and a write",
    "UTCP entry points",
    "entry points of frameworks with no pattern",
    "outside services and databases that no package of the catalog names",
    "services that the code reaches by an address from configuration or a variable",
    "services at an address that the code gives to a function of its own, which sends the request",
    "tests, examples, benchmarks and build scripts",
    "a static folder that a configuration of the framework moves",
    "pages that show a content folder through more than 6 steps, or with no line of the map",
    "the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux",
];

/// One list: sorted by text in byte order, then by place (a null place
/// first, then path, then line with a null line first), with each two
/// equal entries as one.
pub(crate) fn not_looked_for(all: &[ReaderFacts], core: Vec<NotLookedFor>) -> Vec<NotLookedFor> {
    let mut list: Vec<NotLookedFor> = GENERAL
        .iter()
        .map(|text| NotLookedFor {
            text: (*text).to_owned(),
            place: None,
        })
        .collect();
    for facts in all {
        list.extend(facts.facts.not_looked_for.iter().cloned());
    }
    list.extend(core);
    list.sort();
    list.dedup();
    list
}

/// Each fixed text of `notLookedFor` that the core gives (09c): a test
/// checks that each one is safe as markdown.
#[must_use]
pub fn not_looked_for_texts() -> Vec<String> {
    GENERAL
        .iter()
        .copied()
        .chain([
            crate::join::NO_DATA_STORE,
            crate::served::NO_WEBSITE,
            crate::runs::NO_CODE,
            crate::calls::NO_SERVER,
            crate::calls::MANY_SERVERS,
            ikarita_model::FOLDER_NOT_FIXED,
            ikarita_model::SERVED_NOT_HERE,
            ikarita_model::SERVED_WITH_CODE,
        ])
        .map(str::to_owned)
        .collect()
}

#[cfg(test)]
mod tests;
