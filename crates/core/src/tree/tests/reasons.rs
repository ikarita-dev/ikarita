//! The reason of a file and of a folder with no box (12d, D754).

use std::collections::BTreeMap;

use ikarita_model::{
    Facts, Folder, PartFact, PartKind, Place, ReaderId, Role, StepFact, Stop, Tree,
};

use super::super::reasons::facts;
use super::super::words::{kind, left_word};
use super::*;
use crate::run::ReaderFacts;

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
        ("templates/Pages/home.php", Some("HTML of the app")),
        ("templates/mail.txt", Some("templates")),
        ("app/views/a.html.erb", Some("HTML of the app")),
        ("app/views/a.text.erb", Some("templates")),
        ("docker/Dockerfile.j2", Some("templates")),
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
        "HTML of the app"
    );
}

#[test]
fn a_reason_never_repeats_the_name_of_its_row() {
    let scripts = left(LeftOutReason::Scripts);
    let now = core(
        MapMaker::new().map,
        &[],
        &[
            ("db/Migrations/1.php", scripts.clone()),
            ("db/a.md", Reason::Kind("documents")),
            ("images/a.png", Reason::Kind("images")),
            ("routes/web.php", left(LeftOutReason::Configuration)),
            ("script/js/a.js", scripts.clone()),
            ("script/js/b.js", scripts),
            ("style.css", Reason::Kind("styles")),
            ("templates/a.html", Reason::Kind("HTML of the app")),
        ],
    );
    let paths = [
        "db/Migrations/1.php",
        "db/a.md",
        "images/a.png",
        "routes/web.php",
        "script/js/a.js",
        "script/js/b.js",
        "style.css",
        "templates/a.html",
    ];
    let list = text(&rows(&now, &entries(&paths)));
    for line in [
        "  Migrations/ {changes of the database}",
        "images/ {}",
        "routes/ {URLs of the app}",
        "script/ {helper programs}",
        // One row with `script/`.
        "  js/ {helper programs}",
        "style.css {}",
        "templates/ {HTML of the app}",
    ] {
        assert!(list.iter().any(|row| row == line), "{line}: {list:#?}");
    }
}

#[test]
fn the_folder_of_the_map_says_it_and_is_no_box() {
    let map = concat!("docs/", ikarita_model::product_name!(), "/README.md");
    let now = core(
        MapMaker::new().map,
        &[],
        &[("docs/guide.md", Reason::Kind("documents"))],
    );
    let alone = rows(&now, &entries(&[map]));
    let word = "{the map}";
    assert!(text(&alone)[0].ends_with(word), "{:?}", text(&alone));
    assert_eq!(alone.top(".").folders, []);
    // Beside other documents the folder `docs/` stays.
    let beside = rows(&now, &entries(&[map, "docs/guide.md"]));
    assert_eq!(beside.top(".").folders[0].text, "documents");
}

const GO_MODULE: PartKind = PartKind::new("go-module", Role::App, "Go module");
const GO_PACKAGE: PartKind = PartKind::new("go-package", Role::Inside, "Go package");

/// The root package has the files beside `go.mod`, not each folder (D870).
#[test]
fn a_folder_below_a_root_package_says_what_is_in_it() {
    let part = |name: &str, kind: &PartKind, label: &str| {
        let mut part = PartFact::new(
            crate::tests::name(name),
            kind,
            label,
            Place::file("main.go"),
        );
        part.folder = Some(Folder::new(".").unwrap());
        part
    };
    let app = part("go-module:.", &GO_MODULE, "a.dev/shop");
    let mut root = part("go-package:.", &GO_PACKAGE, ".");
    root.parent = Some(app.name.clone());
    let paths = [
        "contrib/a.conf",
        "contrib/a.unit",
        "contrib/b.unit",
        "etc/a.unit",
        "less/a.less",
        "main.go",
        "pages/a.tmpl",
        "pages/b.tmpl",
        "texts/mail.txt.tmpl",
    ];
    let files: Vec<String> = paths.map(str::to_owned).to_vec();
    let tree = Tree {
        root: "/none".into(),
        files: files.clone(),
        submodules: Vec::new(),
    };
    let page = StepFact {
        from: Stop::file("main.go"),
        to: Stop::file("pages/a.tmpl"),
        sure: true,
    };
    let all = [ReaderFacts {
        reader: ReaderId::Go,
        facts: Facts {
            steps: vec![page],
            ..Facts::default()
        },
    }];
    let owned = BTreeMap::from([(root.name.clone(), files)]);
    let found = facts(&tree, &all, &[&app, &root], &owned);
    let mut now = core(
        MapMaker::new()
            .tops(&["go-module:."])
            .inside("go-module:.", &["go-package:."])
            .with("go-module:.", |part| {
                part.label = "a.dev/shop".to_owned();
                part.word = "Go module".to_owned();
            })
            .with("go-package:.", |part| part.label = ".".to_owned())
            .map,
        &[],
        &[],
    );
    now.tree = found;
    let list = text(&rows(&now, &entries(&paths)));
    let folders: Vec<&String> = list.iter().filter(|line| line.contains("/ {")).collect();
    assert_eq!(
        folders,
        [
            "contrib/ {settings}",
            "etc/ {part of Go module a.dev/shop}",
            "less/ {styles}",
            "pages/ {HTML of the app}",
            "texts/ {templates}",
        ]
    );
}
