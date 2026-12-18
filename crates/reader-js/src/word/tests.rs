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

/// The word of the App in the root folder of the files.
fn word_of(files: &[(&str, &str)]) -> (&'static str, Vec<Output>) {
    let repo = repo(files);
    let package = Package::read("package.json", files[0].1.as_bytes());
    let names: HashSet<&str> = HashSet::new();
    let app = App {
        folder: ".".to_owned(),
        source: Source::Package,
    };
    let facts = Facts {
        package: Some(&package),
        worker: false,
        scripted: false,
        served: false,
        names: &names,
    };
    let found = words(&repo, &app, &facts);
    (found.word, found.outputs)
}

#[test]
fn vue_app_and_svelte_app_need_the_package_and_a_file() {
    let vue =
        r#"{ "dependencies": { "vue": "2" }, "devDependencies": { "@vue/cli-service": "5" } }"#;
    assert_eq!(
        word_of(&[("package.json", vue), ("src/App.vue", "")]),
        ("Vue app", vec![Output::Website])
    );
    assert_eq!(
        word_of(&[("package.json", vue), ("src/a.js", "")]).0,
        "Node.js program"
    );
    let svelte = r#"{ "devDependencies": { "svelte": "5" } }"#;
    assert_eq!(
        word_of(&[("package.json", svelte), ("src/App.svelte", "")]).0,
        "Svelte app"
    );
    // A library of components names the framework only as a peer (D237).
    let library = r#"{ "main": "index.js", "peerDependencies": { "vue": "3" } }"#;
    assert_eq!(
        word_of(&[("package.json", library), ("src/Button.vue", "")]).0,
        "library"
    );
    // A Vite app with an index.html keeps its word: its row comes first.
    let vite = r#"{ "dependencies": { "vue": "3" }, "devDependencies": { "vite": "7" } }"#;
    let files = [
        ("package.json", vite),
        ("index.html", ""),
        ("vite.config.ts", ""),
        ("src/App.vue", ""),
    ];
    assert_eq!(word_of(&files).0, "Vite website");
}
