use std::collections::HashSet;

use ikarita_model::Output;

use super::{Facts, words};
use crate::apps::{App, Source};
use crate::manifest::Package;
use crate::support::repo;

#[test]
fn a_package_of_the_repository_is_never_a_tag() {
    let repo = repo(&[("package.json", "{}")]);
    let package = Package::read(
        "package.json",
        br#"{ "main": "a.js", "dependencies": { "react": "1", "hono": "1" } }"#,
    );
    let names: HashSet<&str> = HashSet::from(["hono"]);
    let app = App {
        folder: ".".to_owned(),
        source: Source::Package,
    };
    let found = words(
        &repo,
        &app,
        &Facts {
            package: Some(&package),
            worker: false,
            scripted: false,
            served: false,
            names: &names,
        },
    );
    assert_eq!(found.word, "library");
    assert_eq!(found.outputs, [Output::Library]);
    assert_eq!(found.tags, ["react"]);
}
