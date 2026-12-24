//! The reason of a file and of a folder with no box (12d, D754).

use super::super::words::{kind, left_word};
use super::*;

#[test]
fn a_folder_with_no_box_says_what_most_of_its_files_are() {
    let now = core(
        MapMaker::new().map,
        &[],
        &[
            ("bin/cake", left(LeftOutReason::Scripts)),
            ("tests/a.php", left(LeftOutReason::Tests)),
            ("tests/a.json", Reason::Kind("data files")),
            ("tests/b.php", left(LeftOutReason::Tests)),
            ("vendor/x/a.php", left(LeftOutReason::ThirdParty)),
            ("vendor/y/b.php", left(LeftOutReason::ThirdParty)),
            ("native/a.zig", Reason::NotRead("Zig")),
            ("mix/a.md", Reason::Kind("documents")),
            ("mix/b.css", Reason::Kind("styles")),
            ("mix/c.png", Reason::Kind("images")),
        ],
    );
    let list = text(&rows(
        &now,
        &entries(&[
            "bin/cake",
            "tests/a.php",
            "tests/a.json",
            "tests/b.php",
            "vendor/x/a.php",
            "vendor/y/b.php",
            "native/a.zig",
            "mix/a.md",
            "mix/b.css",
            "mix/c.png",
            "tmp/cache/.gitkeep",
        ]),
    ));
    let folders: Vec<&String> = list.iter().filter(|line| line.contains("/ {")).collect();
    assert_eq!(
        folders,
        [
            "bin/ {command line}",
            "mix/ {documents, images}",
            "native/ {Zig, not read}",
            "tests/ {test code}",
            "tmp/ {empty}",
            "  cache/ {empty}",
            "vendor/ {third-party code}",
        ]
    );
    // One closed row, and the file that keeps an empty folder shows.
    assert!(
        !list
            .iter()
            .any(|line| line.contains("a.php") && line.contains("third"))
    );
    assert!(
        list.iter()
            .any(|line| line.trim_start().starts_with(".gitkeep"))
    );
}

#[test]
fn a_file_says_what_it_is_by_its_name() {
    for (path, word) in [
        (".github/workflows/ci.yml", Some("CI")),
        (".gitignore", Some("settings of git")),
        (".env.example", Some("settings")),
        ("README.md", Some("documents")),
        ("LICENSE-MIT", Some("documents")),
        ("requirements-dev.txt", Some("settings")),
        ("webroot/.htaccess", Some("settings")),
        ("locale/fr/default.po", Some("translations")),
        ("config/locales/fr.yml", Some("translations")),
        ("templates/Pages/home.php", Some("templates")),
        ("public/logo.svg", Some("images")),
        (".profile", None),
        ("tool", None),
    ] {
        assert_eq!(kind(path), word, "{path}");
    }
    assert_eq!(
        left_word(LeftOutReason::Scripts, "bin/cake"),
        "command line"
    );
    assert_eq!(
        left_word(LeftOutReason::Scripts, "db/migrate/1.rb"),
        "migrations"
    );
    assert_eq!(
        left_word(LeftOutReason::Examples, "templates/a.html"),
        "templates"
    );
}
