use super::{Owner, Source, find};
use crate::support::repo;

#[test]
fn a_holder_of_tools_is_no_package_and_the_website_below_it_is_an_app() {
    let repo = repo(&[
        (
            "package.json",
            r#"{ "devDependencies": { "@playwright/test": "1" } }"#,
        ),
        ("web/index.html", "<!doctype html>"),
        ("web/app.js", ""),
    ]);
    let apps = find(&repo);
    assert_eq!(apps.list.len(), 1);
    assert_eq!(
        (apps.list[0].folder.as_str(), apps.list[0].source),
        ("web", Source::Website)
    );
}

#[test]
fn each_run_sign_makes_a_package() {
    let repo = repo(&[
        ("a/package.json", r#"{ "dependencies": { "x": "1" } }"#),
        ("b/package.json", r#"{ "bin": "cli.js" }"#),
        ("c/package.json", r#"{ "name": "c" }"#),
        ("d/package.json", r#"{ "dependencies": { "c": "1" } }"#),
        ("e/package.json", "{}"),
        ("e/vite.config.ts", ""),
        (
            "f/package.json",
            r#"{ "scripts": { "start": "tsx watch src/main.ts" } }"#,
        ),
        ("f/src/main.ts", ""),
        ("g/package.json", "{}"),
        ("g/wrangler.toml", "main = \"src/w.ts\""),
        ("g/src/w.ts", ""),
        ("h/package.json", r#"{ "scripts": { "test": "vitest" } }"#),
        (
            "tests/x/package.json",
            r#"{ "dependencies": { "x": "1" } }"#,
        ),
        (
            "templates/y/package.json",
            r#"{ "dependencies": { "x": "1" } }"#,
        ),
    ]);
    let apps = find(&repo);
    let folders: Vec<&str> = apps.list.iter().map(|app| app.folder.as_str()).collect();
    assert_eq!(folders, ["a", "b", "c", "d", "e", "f", "g"]);
}

#[test]
fn an_app_wins_over_a_crate_in_one_folder_and_a_crate_holds_its_files() {
    let repo = repo(&[
        ("Cargo.toml", "[package]"),
        ("package.json", r#"{ "dependencies": { "react": "1" } }"#),
        ("crates/a/Cargo.toml", "[package]"),
        ("crates/a/x.js", ""),
        ("src/a.ts", ""),
    ]);
    let apps = find(&repo);
    assert_eq!(apps.owner(&repo, "src/a.ts"), Owner::App(0));
    assert_eq!(apps.owner(&repo, "crates/a/x.js"), Owner::Crate("crates/a"));
}

#[test]
fn a_website_in_the_folder_of_a_package_that_only_builds_is_its_own_app() {
    // A Rails app whose package only builds `app/javascript` (D423), with a
    // static website of its own beside the folders of Rails (D433).
    let repo = repo(&[
        (
            "package.json",
            r#"{ "dependencies": { "@hotwired/stimulus": "3" },
                "scripts": { "build": "esbuild app/javascript/*.* --outdir=app/assets/builds" } }"#,
        ),
        ("app/javascript/application.js", ""),
        ("cli-site/index.html", r#"<script src="app.js"></script>"#),
        ("cli-site/app.js", ""),
        (
            "public/help/index.html",
            r#"<script src="help.js"></script>"#,
        ),
        ("public/help/help.js", ""),
        (
            "app/assets/demo/index.html",
            r#"<script src="demo.js"></script>"#,
        ),
        ("app/assets/demo/demo.js", ""),
    ]);
    let apps = find(&repo);
    let found: Vec<(&str, Source)> = apps
        .list
        .iter()
        .map(|app| (app.folder.as_str(), app.source))
        .collect();
    assert_eq!(
        found,
        [(".", Source::Package), ("cli-site", Source::Website)]
    );
}
