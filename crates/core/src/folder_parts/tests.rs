//! The folder parts of 28a, from facts made in the test: the folder of a
//! path, the one part of two readers, the files, the facts and the change.

use ikarita_model::{
    FOLDER_NOT_FIXED, Fact, FactKind, FactName, Facts, Page, Part, PartFact, PartKind, Place,
    ReadFact, ReaderId, STATIC_FOLDER, ServedFact,
};

use crate::build::{CoreMap, build_map};
use crate::change::{PartChangeKind, change};
use crate::run::ReaderFacts;
use crate::tests::kinds::{CRATE, MODULE};
use crate::tests::{MemoryFiles, folder, name, part, strings, tree};

const APP_FILES: [&str; 11] = [
    "app/lib/a.ts",
    "app/lib/terms.json",
    "app/package.json",
    "app/public/.gitkeep",
    "app/public/help.html",
    "app/public/js/menu.js",
    "app/public/logo.svg",
    "content/.hidden",
    "content/lessons/one.mdx",
    "content/lessons/two.mdx",
    "content/readme.MD",
];

fn child(stable_name: &str, kind: &PartKind, parent: &str, path: &str) -> PartFact {
    let mut part = part(stable_name, kind, path);
    part.parent = Some(name(parent));
    part.own_files = strings(&[path]);
    part
}

fn static_folder(path: &str, parent: &str, file: &str) -> PartFact {
    let mut part = child(
        &format!("static-folder:{path}"),
        &STATIC_FOLDER,
        parent,
        file,
    );
    part.own_files = Vec::new();
    part.folder = Some(folder(path));
    part.facts = vec![Fact {
        name: FactName::ServedAt,
        value: "/".to_owned(),
    }];
    part
}

fn read(path: &str, open: bool) -> ReadFact {
    ReadFact {
        from: name("module:a"),
        path: path.to_owned(),
        open,
        place: Place::line("app/lib/a.ts", 3),
    }
}

/// The website `app` with its static folder and one file that reads.
fn website(reads: Vec<ReadFact>) -> Facts {
    let mut app = part("crate:app", &CRATE, "app/package.json");
    app.folder = Some(folder("app"));
    app.own_files = strings(&["app/package.json"]);
    app.pages = vec![Page {
        label: "/help.html".to_owned(),
        pattern: "html-page".to_owned(),
        place: Place::file("app/public/help.html"),
    }];
    Facts {
        parts: vec![
            app,
            child("module:a", &MODULE, "crate:app", "app/lib/a.ts"),
            static_folder("app/public", "crate:app", "app/public/logo.svg"),
            child(
                "module:menu",
                &MODULE,
                "static-folder:app/public",
                "app/public/js/menu.js",
            ),
        ],
        reads,
        ..Facts::default()
    }
}

fn made(files: &[&str], all: Vec<(ReaderId, Facts)>) -> CoreMap {
    let bytes = files.iter().fold(MemoryFiles::default(), |bytes, path| {
        bytes.with(path, path.as_bytes())
    });
    let all = all
        .into_iter()
        .map(|(reader, facts)| ReaderFacts { reader, facts })
        .collect();
    build_map(&tree(files), all, &bytes).expect("a map")
}

fn js(reads: Vec<ReadFact>) -> CoreMap {
    made(&APP_FILES, vec![(ReaderId::Js, website(reads))])
}

fn find<'a>(made: &'a CoreMap, part: &str) -> &'a Part {
    made.map
        .parts
        .iter()
        .find(|item| item.name.as_str() == part)
        .expect("the part")
}

fn facts(part: &Part) -> Vec<(&'static str, &str)> {
    part.facts
        .iter()
        .map(|fact| (fact.name.as_str(), fact.value.as_str()))
        .collect()
}

/// The targets of the lines `reads-folder`, with the name of each.
fn targets(made: &CoreMap) -> Vec<(String, String)> {
    made.map
        .relations
        .iter()
        .flat_map(|relation| relation.found.iter().map(move |found| (relation, found)))
        .filter(|(_, found)| found.fact == FactKind::ReadsFolder)
        .map(|(relation, found)| {
            assert!(!relation.exact);
            (
                relation.to.to_string(),
                found.name.clone().unwrap_or_default(),
            )
        })
        .collect()
}

fn entries(made: &CoreMap) -> usize {
    let list = &made.map.not_looked_for;
    list.iter()
        .filter(|entry| entry.text == FOLDER_NOT_FIXED)
        .count()
}

#[test]
fn the_folder_of_a_path_is_the_first_with_no_code() {
    let content = ("content-folder:content".to_owned(), "content".to_owned());
    let public = ("static-folder:app/public".to_owned(), "public".to_owned());
    for (path, to) in [
        ("content", Some(&content)),
        ("content/lessons", Some(&content)),
        ("content/lessons/one.mdx", Some(&content)),
        ("app/public/logo.svg", Some(&public)),
        ("app/public", Some(&public)),
        // A file beside code stays a file of its part.
        ("app/lib/terms.json", None),
        ("app", None),
        (".", None),
        ("gone", None),
        ("content/gone.mdx", None),
    ] {
        let made = js(vec![read(path, false)]);
        assert_eq!(targets(&made).first(), to, "{path}");
        assert_eq!(entries(&made), 0, "{path}");
    }
}

#[test]
fn an_open_path_gives_its_folder_or_an_entry() {
    let made = js(vec![read("content/lessons", true)]);
    assert_eq!(targets(&made).len(), 1);
    assert_eq!(entries(&made), 0);
    let made = js(vec![read("app", true)]);
    assert_eq!((targets(&made).len(), entries(&made)), (0, 1));
    let made = js(vec![read("gone", true)]);
    assert_eq!((targets(&made).len(), entries(&made)), (0, 0));
}

#[test]
fn a_folder_part_owns_its_files_also_markdown_and_has_its_facts() {
    let made = js(vec![read("content", false)]);
    let content = find(&made, "content-folder:content");
    assert_eq!(
        content.files,
        [
            "content/lessons/one.mdx",
            "content/lessons/two.mdx",
            "content/readme.MD"
        ]
    );
    assert_eq!(
        facts(content),
        [("files", "2 .mdx, 1 .MD"), ("folders", "lessons")]
    );
    assert_eq!(content.code, Place::file("content/readme.MD"));
    let public = find(&made, "static-folder:app/public");
    assert_eq!(
        public.files,
        ["app/public/help.html", "app/public/logo.svg"]
    );
    assert_eq!(
        facts(public),
        [("files", "1 .html, 1 .svg"), ("served-at", "/")]
    );
    // Its page is on it, not on the App.
    assert_eq!(public.pages.len(), 1);
    assert_eq!(find(&made, "crate:app").pages, []);
}

#[test]
fn the_groups_of_the_files() {
    let value = |files: &[&str]| super::files_value(&strings(files));
    assert_eq!(
        value(&["a/b.svg", "LICENSE", "c.d.svg"]),
        "2 .svg, 1 LICENSE"
    );
    assert_eq!(
        value(&["a.e", "a.d", "a.c", "a.b", "b.b"]),
        "2 .b, 1 .c, 1 .d, 1 other"
    );
    assert_eq!(value(&["x."]), "1 x.");
    assert_eq!(value(&[]), "0");
}

#[test]
fn at_most_five_folders() {
    let mut files: Vec<String> = ["f", "e", "d", "c", "b", "a"]
        .iter()
        .map(|name| format!("content/{name}/x.md"))
        .collect();
    files.push("app/lib/a.ts".to_owned());
    files.push("app/package.json".to_owned());
    files.push("app/public/logo.svg".to_owned());
    files.push("app/public/js/menu.js".to_owned());
    files.push("app/public/help.html".to_owned());
    let files: Vec<&str> = files.iter().map(String::as_str).collect();
    let made = made(
        &files,
        vec![(ReaderId::Js, website(vec![read("content", false)]))],
    );
    let content = find(&made, "content-folder:content");
    assert_eq!(facts(content)[1], ("folders", "a, b, c, d, e, …"));
}

#[test]
fn a_folder_with_nothing_that_counts_is_no_part_and_gives_no_line() {
    let files = [
        "app/lib/a.ts",
        "app/package.json",
        "app/public/.gitkeep",
        "content/.gitkeep",
    ];
    let mut facts = website(vec![read("content", false), read("app/public", false)]);
    facts
        .parts
        .retain(|part| part.name.as_str() != "module:menu");
    facts.parts[0].pages.clear();
    facts.parts[2].code = Place::file("app/public/.gitkeep");
    let made = made(&files, vec![(ReaderId::Js, facts)]);
    let names: Vec<&str> = made.map.parts.iter().map(|p| p.name.as_str()).collect();
    assert_eq!(names, ["crate:app", "module:a"]);
    assert_eq!(made.map.relations, []);
    assert_eq!(made.contents.len(), 2);
}

#[test]
fn a_folder_of_code_parts_only_stays_with_the_count_zero() {
    let files = ["app/lib/a.ts", "app/package.json", "app/public/js/menu.js"];
    let mut facts = website(Vec::new());
    facts.parts[0].pages.clear();
    facts.parts[2].code = Place::file("app/public/js/menu.js");
    let made = made(&files, vec![(ReaderId::Js, facts)]);
    let public = find(&made, "static-folder:app/public");
    assert_eq!(public.facts[0].value, "0");
}

#[test]
fn two_readers_give_one_folder() {
    // A second App of another reader in the same folder, which also reads
    // the content and also has the static folder.
    let mut rails = part("crate:rails", &CRATE, "app/lib/terms.json");
    rails.folder = Some(folder("app"));
    let second = Facts {
        parts: vec![
            rails,
            static_folder("app/public", "crate:rails", "app/public/logo.svg"),
        ],
        reads: vec![ReadFact {
            from: name("crate:rails"),
            ..read("content/lessons/one.mdx", false)
        }],
        ..Facts::default()
    };
    let made = made(
        &APP_FILES,
        vec![
            (ReaderId::Js, website(vec![read("content", false)])),
            (ReaderId::Ruby, second),
        ],
    );
    assert_eq!(targets(&made).len(), 2);
    let count = |kind: &str| {
        let parts = &made.map.parts;
        parts
            .iter()
            .filter(|part| part.kind.as_str() == kind)
            .count()
    };
    assert_eq!((count("content-folder"), count("static-folder")), (1, 1));
}

#[test]
fn a_served_static_folder_keeps_the_line_of_a_worker_of_another_app() {
    let mut worker = part("crate:edge", &CRATE, "edge/w.toml");
    worker.folder = Some(folder("edge"));
    let edge = Facts {
        parts: vec![worker],
        served: vec![ServedFact {
            from_path: "edge/main.js".to_owned(),
            to_path: "app/public".to_owned(),
            place: Place::line("edge/w.toml", 4),
            name: "../app/public".to_owned(),
        }],
        ..Facts::default()
    };
    let mut files = APP_FILES.to_vec();
    files.push("edge/w.toml");
    let made = made(
        &files,
        vec![
            (ReaderId::Wrangler, edge),
            (ReaderId::Js, website(Vec::new())),
        ],
    );
    let line = &made.map.relations[0];
    assert_eq!(line.to.as_str(), "static-folder:app/public");
    assert_eq!(line.found[0].fact, FactKind::ServedFolder);
}

#[test]
fn a_changed_lesson_changes_only_the_content_folder() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for content in &mut now.contents {
        if content.part.as_str() == "content-folder:content" {
            content.files[0].sha256 = "other".to_owned();
            content.files.remove(2);
        }
    }
    let data = change(&now, &before);
    assert_eq!(data.parts.len(), 1);
    let item = &data.parts[0];
    assert_eq!(item.part.as_str(), "content-folder:content");
    assert_eq!(item.change, Some(PartChangeKind::Changed));
    assert_eq!(item.files, ["content/lessons/one.mdx", "content/readme.MD"]);
    // The part that reads it, and on level 1 its App.
    let affected: Vec<&str> = data
        .levels
        .iter()
        .flat_map(|level| &level.boxes)
        .filter(|item| item.mark.as_str() == "may-be-affected")
        .map(|item| item.part.as_str())
        .collect();
    assert!(affected.contains(&"module:a"), "{affected:?}");
}

#[test]
fn a_changed_reader_does_not_mark_the_content_folder() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for content in &mut now.contents {
        if content.part.as_str() == "module:a" {
            content.files[0].sha256 = "other".to_owned();
        }
    }
    let data = change(&now, &before);
    let marked = |level: &crate::change::LevelChange| {
        level
            .boxes
            .iter()
            .any(|item| item.part.as_str() == "content-folder:content")
    };
    assert!(!data.levels.iter().any(marked));
}

#[test]
fn a_new_page_that_shows_the_folder_does_not_change_it() {
    let before = js(vec![read("content", false)]);
    let mut now = before.clone();
    for part in &mut now.map.parts {
        if part.name.as_str() == "content-folder:content" {
            part.facts.push(Fact {
                name: FactName::ShownAt,
                value: "/learn".to_owned(),
            });
        }
    }
    assert_eq!(change(&now, &before).parts, []);
}
