//! What the map did not look for (07a; 02b, D46).

use ikarita_model::{Facts, NotLookedFor, Place, ReaderId};

use super::{GENERAL, NO_REQUESTS, all_outside, not_looked_for, of_requests, outside};
use crate::frameworks::{Followed, Stack};
use crate::run::ReaderFacts;

fn entry(text: &str, place: Option<Place>) -> NotLookedFor {
    NotLookedFor {
        text: text.to_owned(),
        place,
    }
}

fn texts(list: &[NotLookedFor]) -> Vec<&str> {
    list.iter().map(|entry| entry.text.as_str()).collect()
}

#[test]
fn the_general_entries_are_always_present() {
    let list = not_looked_for(&[], Vec::new());
    let mut general = GENERAL.to_vec();
    general.extend(NO_REQUESTS);
    general.sort_unstable();
    assert_eq!(texts(&list), general);
    assert!(list.iter().all(|entry| entry.place.is_none()));
    assert_eq!(
        general,
        [
            "UTCP entry points",
            "a static folder that a configuration of the framework moves",
            "calls over the network with no fixed address or path in the code",
            "entry points of frameworks with no pattern",
            "outside services and databases that no package of the catalog names",
            "pages that show a content folder through more than 6 steps, or with no line of the map",
            "services at an address that the code gives to a function of its own, which sends the request",
            "services that the code reaches by an address from configuration or a variable",
            "tests, examples, benchmarks and build scripts",
            "the path of a request through the code",
            "the tables of a database, and the code that reads or writes them",
        ]
    );
}

#[test]
fn the_entries_of_the_readers_and_of_the_core_are_sorted_and_equal_entries_are_one() {
    let syntax = "files with a syntax error";
    let rust = ReaderFacts {
        reader: ReaderId::Rust,
        facts: Facts {
            not_looked_for: vec![
                entry(syntax, Some(Place::file("src/b.rs"))),
                entry(syntax, Some(Place::file("src/a.rs"))),
                entry(GENERAL[0], None),
            ],
            ..Facts::default()
        },
    };
    let go = ReaderFacts {
        reader: ReaderId::Go,
        facts: Facts {
            not_looked_for: vec![entry(syntax, Some(Place::file("src/a.rs")))],
            ..Facts::default()
        },
    };
    let binding = "binding names with no data store in a Wrangler file";
    let core = vec![
        entry(binding, Some(Place::line("src/a.rs", 9))),
        entry(binding, Some(Place::line("src/a.rs", 2))),
        entry(binding, Some(Place::file("src/a.rs"))),
        entry(binding, None),
    ];
    let list = not_looked_for(&[rust, go], core);
    let ours: Vec<&NotLookedFor> = list
        .iter()
        .filter(|entry| entry.text == syntax || entry.text == binding)
        .collect();
    assert_eq!(
        ours,
        [
            &entry(binding, None),
            &entry(binding, Some(Place::file("src/a.rs"))),
            &entry(binding, Some(Place::line("src/a.rs", 2))),
            &entry(binding, Some(Place::line("src/a.rs", 9))),
            &entry(syntax, Some(Place::file("src/a.rs"))),
            &entry(syntax, Some(Place::file("src/b.rs"))),
        ]
    );
    assert_eq!(
        list.len(),
        GENERAL.len() + NO_REQUESTS.len() + 6,
        "one entry for each equal pair"
    );
}

#[test]
fn a_map_says_only_what_is_true_for_its_own_apps() {
    let found = |stacks: &[(Stack, usize)], others| {
        of_requests(&Followed {
            stacks: stacks.iter().copied().collect(),
            others,
        })
    };
    assert_eq!(found(&[], true), NO_REQUESTS);
    let rails = "which code of a Rails app reads a table, and which code writes it";
    assert_eq!(found(&[(Stack::Rails, 1)], false), [rails]);
    assert_eq!(
        found(&[(Stack::Rails, 2)], true),
        [
            rails,
            "the path of a request, and the tables of a database, outside the Rails apps",
        ]
    );
}

#[test]
fn the_code_outside_the_apps_has_the_names_of_the_apps_that_are_there() {
    let end = |apps: &[(Stack, bool)]| {
        let text = outside(apps);
        text.split(" outside ").nth(1).map(str::to_owned)
    };
    let one = (Stack::Laravel, false);
    assert_eq!(end(&[one]).as_deref(), Some("the Laravel app"));
    let all = [one, (Stack::Next, true), (Stack::Go, false)];
    assert_eq!(
        end(&all).as_deref(),
        Some("the Laravel app, the Next.js apps and the Go app")
    );
    // Each one is in the list of the texts: none, one or more of seven.
    assert_eq!(all_outside().len(), 3_usize.pow(7) - 1);
    assert!(all_outside().contains(&outside(&all)));
}
