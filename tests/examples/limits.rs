//! What a map says that it did not look for in the requests and the tables
//! (39b): only what is true for the apps of its own repository.

use std::path::Path;

use ikarita_model::Reader;

use super::harness::map_of;

const NONE: [&str; 2] = [
    "the path of a request through the code",
    "the tables of a database, and the code that reads or writes them",
];
const JOB: &str = "tables that only a job or a command uses";
const NO_MODEL: &str = "tables with no model that only a job or a command uses";

/// The entries about requests and tables of the map of an example.
fn lines(example: &str) -> Vec<String> {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let made = map_of(&folder.join(example).join("repo"), &readers).expect("the map");
    let all = made.map.not_looked_for.into_iter();
    let all = all.filter(|own| own.place.is_none()).map(|own| own.text);
    let own = all.filter(|text| {
        let start = [
            "the path of a request",
            "the tables of",
            "tables ",
            "which code",
        ];
        start.iter().any(|own| text.starts_with(own))
    });
    own.collect()
}

#[test]
fn a_map_names_no_framework_that_the_repository_does_not_have() {
    let all: [(&str, &[&str]); 11] = [
        ("python-flask-routes", &NONE),
        ("python-django-shop", &[JOB]),
        ("php-symfony-desk", &NONE),
        ("rust-one-crate", &NONE),
        (
            "ruby-rails-workshop",
            &["which code of a Rails app reads a table, and which code writes it"],
        ),
        ("php-laravel-theatre", &[NO_MODEL]),
        ("php-cakephp-workshop", &[NO_MODEL]),
        ("go-request-workshop", &[JOB]),
        // The library of the app has the path of its requests too.
        ("rust-request-library", &[JOB]),
        (
            "js-next-workshop",
            &["tables of a Next.js app that do not come from Prisma or Drizzle"],
        ),
        (
            "js-next-and-worker",
            &[
                "tables of a Next.js app that do not come from Prisma or Drizzle",
                "the path of a request, and the tables of a database, outside the Next.js app",
            ],
        ),
    ];
    for (example, expected) in all {
        assert_eq!(lines(example), expected, "{example}");
    }
}
