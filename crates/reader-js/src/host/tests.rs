use crate::apps::{Source, find};
use crate::browser::joins;
use crate::support::repo;

/// The Apps of a repository: the folder, and `joins` for one that goes into
/// the box of its host.
fn apps(files: &[(&str, &str)]) -> Vec<(String, bool)> {
    let repo = repo(files);
    find(&repo)
        .list
        .iter()
        .map(|app| (app.folder.clone(), joins(&repo, app)))
        .collect()
}

fn one(folder: &str, joins: bool) -> Vec<(String, bool)> {
    vec![(folder.to_owned(), joins)]
}

const VITE: &str = r#"{ "scripts": { "build": "vite build", "dev": "vite" } }"#;

#[test]
fn a_package_that_builds_with_vite_joins_only_a_host() {
    let files = |host: &'static str| {
        [
            ("composer.json", "{}"),
            ("package.json", VITE),
            ("vite.config.js", ""),
            ("resources/js/app.js", ""),
            (host, ""),
        ]
    };
    assert_eq!(apps(&files("artisan")), one(".", true));
    assert_eq!(apps(&files("config/application.rb")), one(".", true));
    assert_eq!(apps(&files("README.md")), one(".", false));
}

#[test]
fn a_package_that_only_builds_joins_a_python_project() {
    let python = |package: &'static str, file: &'static str| {
        apps(&[
            ("manage.py", ""),
            ("package.json", package),
            ("vite.config.js", ""),
            ("assets/app.js", ""),
            (file, ""),
        ])
    };
    assert_eq!(python(VITE, "x.md"), one(".", true));
    assert_eq!(python(VITE, "index.html"), one(".", false));
    let server = r#"{ "scripts": { "start": "node chat/server.js", "build": "vite build" } }"#;
    assert_eq!(python(server, "chat/server.js"), one(".", false));
}

#[test]
fn in_the_folder_of_a_php_app_only_a_program_or_a_website_stays_beside() {
    let php = |package: &'static str, file: &'static str| {
        apps(&[
            ("composer.json", "{}"),
            ("bin/console", ""),
            ("assets/app.js", ""),
            ("package.json", package),
            (file, ""),
        ])
    };
    let tools = r#"{ "devDependencies": { "sass": "1" }, "scripts": { "build": "node dev/build/esbuild.mjs", "own": "chown -R a b" } }"#;
    assert_eq!(php(tools, "dev/build/esbuild.mjs"), one(".", true));
    let server = r#"{ "scripts": { "start": "node chat/server.js", "build": "encore dev" } }"#;
    assert_eq!(php(server, "chat/server.js"), one(".", false));
    assert_eq!(php(VITE, "index.html"), one(".", false));
    assert_eq!(
        php(r#"{ "main": "assets/app.js" }"#, "x.md"),
        one(".", false)
    );
}

#[test]
fn a_copied_library_in_the_served_folder_is_no_website() {
    let page = "<script src=\"a.js\"></script>";
    let files = [
        ("composer.json", "{}"),
        ("artisan", ""),
        ("public/libs/picker/index.html", page),
        ("public/libs/picker/a.js", ""),
        ("public/libs/picker/package.json", r#"{ "main": "a.js" }"#),
        ("site/index.html", page),
        ("site/a.js", ""),
    ];
    let repo = repo(&files);
    let list = find(&repo).list;
    assert_eq!(list.len(), 1, "{list:?}");
    assert_eq!(
        (list[0].folder.as_str(), list[0].source),
        ("site", Source::Website)
    );
}

#[test]
fn the_import_map_of_symfony() {
    let files = [
        ("api/composer.json", "{}"),
        ("api/bin/console", ""),
        ("api/importmap.php", ""),
        ("api/assets/app.js", ""),
    ];
    assert_eq!(apps(&files), one("api/assets", true));
}
