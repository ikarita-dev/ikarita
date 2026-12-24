use std::collections::BTreeMap;

use ikarita_model::{LeftOutReason, Map, Span, StableName};

use super::words::{kind, left_word};
use super::{Entry, EntryKind, PartTree, Reason, Row, Sign, TreeFacts, TreeInput, tree_rows};
use crate::build::CoreMap;
use crate::tests::maps::MapMaker;
use crate::tests::name;

fn entry(path: &str, sign: Option<Sign>) -> Entry {
    Entry {
        path: path.to_owned(),
        kind: EntryKind::File,
        sign,
    }
}

fn entries(paths: &[&str]) -> Vec<Entry> {
    paths.iter().map(|path| entry(path, None)).collect()
}

/// A map with its folders and the reasons of some files.
fn core(map: Map, folders: &[(&str, &str)], reasons: &[(&str, Reason)]) -> CoreMap {
    CoreMap {
        map,
        contents: Vec::new(),
        tree: TreeFacts {
            folders: folders
                .iter()
                .map(|(name, folder)| (StableName::from_text(name), (*folder).to_owned()))
                .collect(),
            reasons: reasons
                .iter()
                .map(|(path, reason)| ((*path).to_owned(), reason.clone()))
                .collect::<BTreeMap<_, _>>(),
        },
    }
}

fn rows(now: &CoreMap, entries: &[Entry]) -> PartTree {
    tree_rows(&TreeInput {
        now,
        before: None,
        removed: &[],
        entries,
        leaves: false,
    })
}

/// The list as text: `folder/ {word} #part`, two spaces for each depth.
fn text(tree: &PartTree) -> Vec<String> {
    fn line(tree: &PartTree, text: &str, parts: &[i64], depth: usize) -> String {
        let (mark, name) = text
            .split_once('/')
            .filter(|(_, name)| !name.is_empty())
            .unwrap_or(("", text));
        let digits = mark.trim_end_matches(|c: char| !c.is_ascii_digit());
        let word = digits
            .parse::<usize>()
            .map_or(String::new(), |at| format!(" {{{}}}", tree.words[at]));
        let sign = &mark[digits.len()..];
        let parts: String = parts.iter().map(|at| format!(" #{at}")).collect();
        let sign = if sign.is_empty() {
            String::new()
        } else {
            format!(" {sign}")
        };
        format!("{}{name}{sign}{word}{parts}", "  ".repeat(depth))
    }
    fn walk(tree: &PartTree, rows: &[Row], depth: usize, out: &mut Vec<String>) {
        let mut at = 0;
        while at < rows.len() {
            let numbers = |rows: &[Row]| -> Vec<i64> {
                rows.iter()
                    .map_while(|row| match row {
                        Row::Part(at) => Some(*at),
                        _ => None,
                    })
                    .collect()
            };
            match &rows[at] {
                Row::Part(_) => at += 1,
                Row::File(name) => {
                    let parts = numbers(&rows[at + 1..]);
                    out.push(line(tree, name, &parts, depth));
                    at += 1 + parts.len();
                }
                Row::Folder(items) => {
                    let Some(Row::File(name)) = items.first() else {
                        panic!("a folder with no name");
                    };
                    let parts = numbers(&items[1..]);
                    out.push(line(tree, name, &parts, depth));
                    walk(tree, &items[1 + parts.len()..], depth + 1, out);
                    at += 1;
                }
            }
        }
    }
    let mut out = Vec::new();
    walk(tree, &tree.rows, 0, &mut out);
    out
}

fn left(reason: LeftOutReason) -> Reason {
    Reason::Left(reason)
}

#[test]
fn the_order_is_the_order_of_the_file_list_of_github() {
    // The first page of github.com/rust-lang/rust/tree/master/src/tools has
    // `rustc-perf`, `rustdoc-js`, `rustdoc`: a folder counts with its `/`.
    let now = core(MapMaker::new().map, &[], &[]);
    let paths = [
        "rustdoc/a",
        "rustdoc-js/a",
        "Zed/a",
        "app/a",
        ".github/a",
        "composer.json",
        "README.md",
        ".env",
        "10.txt",
        "2.txt",
        "a_b",
        "a.b",
    ];
    let list = text(&rows(&now, &entries(&paths)));
    let top: Vec<&str> = list
        .iter()
        .filter(|line| !line.starts_with(' '))
        .map(|line| line.split(" {").next().unwrap_or(line))
        .collect();
    assert_eq!(
        top,
        [
            ".github/",
            "Zed/",
            "app/",
            "rustdoc-js/",
            "rustdoc/",
            ".env",
            "10.txt",
            "2.txt",
            "README.md",
            "a.b",
            "a_b",
            "composer.json"
        ]
    );
}

#[test]
fn each_part_is_on_the_row_of_its_folder_or_its_file_or_under_it() {
    let map = MapMaker::new()
        .part("crate:api", None)
        .with("crate:api", |part| {
            part.code.path = "api/src/lib.rs".to_owned()
        })
        .part("module:api::store", Some("crate:api"))
        .with("module:api::store", |part| {
            part.code.path = "api/src/store.rs".to_owned();
        })
        .part("module:api::store::files", Some("module:api::store"))
        .with("module:api::store::files", |part| {
            part.code.path = "api/src/store.rs".to_owned();
            part.span = Some(Span {
                path: "api/src/store.rs".to_owned(),
                first_line: 4,
                last_line: 9,
            });
        })
        .part("module:api::routes", Some("crate:api"))
        .with("module:api::routes", |part| {
            part.code.path = "api/src/routes/mod.rs".to_owned();
        })
        .part("go-module:api", None)
        .with("go-module:api", |part| {
            part.code.path = "api/go.mod".to_owned()
        })
        .part("d1:shop", None)
        .map;
    let now = core(
        map,
        // The folder of the modules of `store` is not on the disk.
        &[
            ("crate:api", "api"),
            ("go-module:api", "api"),
            ("module:api::store", "api/src/store"),
        ],
        &[],
    );
    let at = |text: &str| {
        let name = name(text);
        now.map
            .parts
            .iter()
            .position(|part| part.name == name)
            .expect("a part")
    };
    let list = text(&rows(
        &now,
        &entries(&[
            "api/src/lib.rs",
            "api/src/routes/mod.rs",
            "api/src/store.rs",
        ]),
    ));
    let (api, go) = (at("crate:api"), at("go-module:api"));
    assert_eq!(
        list,
        [
            // Two Apps in one folder: a row for each, under the folder.
            format!("api/ #-1 #{api} #{go}"),
            "  src/".to_owned(),
            format!("    routes/ #{}", at("module:api::routes")),
            "      mod.rs {}".to_owned(),
            "    lib.rs {}".to_owned(),
            format!(
                "    store.rs #{} #{}",
                at("module:api::store"),
                at("module:api::store::files")
            ),
        ]
    );
}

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
fn the_signs_of_the_files_and_what_leaves_the_computer() {
    let map = MapMaker::new()
        .part("module:used", None)
        .with("module:used", |part| {
            part.code.path = "src/used.rs".to_owned()
        })
        .map;
    let now = core(map, &[], &[]);
    let list = [
        entry("new/a.md", Some(Sign::New)),
        entry("old/a.md", Some(Sign::Removed)),
        entry("secret/salary.xlsx", Some(Sign::NotCommitted)),
        entry("src/used.rs", Some(Sign::NotCommitted)),
        entry("src/x.rs", Some(Sign::Changed)),
    ];
    let input = |leaves| TreeInput {
        now: &now,
        before: None,
        removed: &[],
        entries: &list,
        leaves,
    };
    assert_eq!(
        text(&tree_rows(&input(false))),
        [
            "new/ + {}",
            "  a.md + {}",
            "old/ -",
            "  a.md -",
            "secret/ ? {}",
            "  salary.xlsx ? {}",
            "src/",
            "  used.rs + #0",
            "  x.rs ~ {}",
        ]
    );
    let left = text(&tree_rows(&input(true)));
    assert!(
        !left
            .iter()
            .any(|line| line.contains("s") && line.contains('?'))
    );
    assert!(left.contains(&"  used.rs + #0".to_owned()), "{left:?}");
}

#[test]
fn a_very_large_repository_counts_the_files_of_its_deepest_folders() {
    let now = core(MapMaker::new().map, &[], &[]);
    let mut paths: Vec<String> = (0..4000).map(|at| format!("top/{at}.md")).collect();
    paths.extend((0..1500).map(|at| format!("a/b/{at}.md")));
    paths.push("a/b/c/one.md".to_owned());
    let paths: Vec<&str> = paths.iter().map(String::as_str).collect();
    let tree = rows(&now, &entries(&paths));
    let list = text(&tree);
    assert!(list.contains(&"    c/ {1 file not listed}".to_owned()));
    assert!(list.contains(&"  b/ {1500 files not listed}".to_owned()));
    assert_eq!(
        list.iter().filter(|line| line.contains(".md")).count(),
        4000
    );
}

#[test]
fn a_link_and_another_repository_are_one_row_each() {
    let now = core(MapMaker::new().map, &[], &[]);
    let list = [
        Entry {
            kind: EntryKind::Link,
            ..entry("CLAUDE.md", None)
        },
        Entry {
            kind: EntryKind::Repository,
            ..entry("lib/other/", None)
        },
    ];
    assert_eq!(
        text(&rows(&now, &list)),
        [
            "lib/ {another repository}",
            "  other/ {another repository}",
            "CLAUDE.md {a link}"
        ]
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
