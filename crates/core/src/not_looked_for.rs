//! What the map did not look for (07a; 02b, D46): the general entries,
//! the entries of each reader that ran and the entries of the core.

use ikarita_model::NotLookedFor;

use crate::frameworks::{Followed, Stack, followed};
use crate::run::ReaderFacts;

/// The general entries (02b; 21a; 22a; 28a; 33a). No reader gives them; they are always
/// present, also when a reader did not run. The Docs of the site list
/// each one (D186), and a test checks it.
pub const GENERAL: [&str; 9] = [
    "calls over the network with no fixed address or path in the code",
    "UTCP entry points",
    "entry points of frameworks with no pattern",
    "outside services and databases that no package of the catalog names",
    "services that the code reaches by an address from configuration or a variable",
    "services at an address that the code gives to a function of its own, which sends the request",
    "tests, examples, benchmarks and build scripts",
    "a static folder that a configuration of the framework moves",
    "pages that show a content folder through more than 6 steps, or with no line of the map",
];

/// The entries of a repository in which the map follows no request (39b).
pub const NO_REQUESTS: [&str; 2] = [
    "the path of a request through the code",
    "the tables of a database, and the code that reads or writes them",
];

/// What the map does not find about the requests and the tables of this
/// repository: only what is true for its own apps (39b).
fn of_requests(found: &Followed) -> Vec<String> {
    if found.stacks.is_empty() {
        return NO_REQUESTS.map(str::to_owned).to_vec();
    }
    let limits = found.stacks.keys().map(|own| own.limit().to_owned());
    let mut list: Vec<String> = limits.collect();
    if found.others {
        let apps = found.stacks.iter();
        let apps: Vec<(Stack, bool)> = apps.map(|(own, count)| (*own, *count > 1)).collect();
        list.push(outside(&apps));
    }
    list
}

/// The entry of the code outside the apps that the map follows; true for a
/// framework with more than one app.
fn outside(apps: &[(Stack, bool)]) -> String {
    let words = apps.iter().map(|(own, many)| {
        let end = if *many { "apps" } else { "app" };
        format!("the {} {end}", own.word())
    });
    let words: Vec<String> = words.collect();
    let words = match words.split_last() {
        Some((last, [])) => last.clone(),
        Some((last, first)) => format!("{} and {last}", first.join(", ")),
        None => String::new(),
    };
    format!("the path of a request, and the tables of a database, outside {words}")
}

/// Each text of `outside`: no app, one app or more of each framework.
fn all_outside() -> Vec<String> {
    let mut all: Vec<Vec<(Stack, bool)>> = vec![Vec::new()];
    for stack in Stack::ALL {
        let with = |many: bool| {
            let own = all.iter().cloned();
            own.map(move |mut apps| {
                apps.push((stack, many));
                apps
            })
        };
        let more: Vec<_> = with(false).chain(with(true)).collect();
        all.extend(more);
    }
    all.retain(|apps| !apps.is_empty());
    all.iter().map(|apps| outside(apps)).collect()
}

/// One list: sorted by text in byte order, then by place (a null place
/// first, then path, then line with a null line first), with each two
/// equal entries as one.
pub(crate) fn not_looked_for(all: &[ReaderFacts], core: Vec<NotLookedFor>) -> Vec<NotLookedFor> {
    let general = GENERAL.map(str::to_owned).into_iter();
    let mut list: Vec<NotLookedFor> = general
        .chain(of_requests(&followed(all)))
        .map(|text| NotLookedFor { text, place: None })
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
        .chain(NO_REQUESTS)
        .chain(Stack::ALL.map(Stack::limit))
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
        .chain(crate::outside::TEXTS)
        .map(str::to_owned)
        .chain(all_outside())
        .collect()
}

#[cfg(test)]
mod tests;
