//! The map data and the content of each part, from facts made in the
//! test (07a).

use ikarita_model::{
    FactKind, Facts, Found, Output, Place, ReaderId, Relation, Span, Text, UsesFact, UsesTarget,
};

use super::build_map;
use crate::content::{FileHash, PartContent};
use crate::error::CoreError;
use crate::hash::sha256_hex;
use crate::run::ReaderFacts;
use crate::tests::kinds::{CRATE, D1, MODULE};
use crate::tests::{MemoryFiles, folder, name, part, strings, tree};

const API: &[u8] = b"//! The api.\npub fn f() {}\nmod inner {\n    fn g() {}\n}\n";

const FILES: &[&str] = &[
    "Cargo.toml",
    "README.md",
    "build.rs",
    "src/api.rs",
    "src/api/extra.txt",
    "src/lib.rs",
    "tools/Cargo.toml",
    "tools/src/main.rs",
    "wrangler.toml",
];

fn files() -> MemoryFiles {
    FILES
        .iter()
        .fold(MemoryFiles::default(), |files, path| {
            files.with(path, format!("the bytes of {path}\n").as_bytes())
        })
        .with("src/api.rs", API)
}

fn facts() -> Vec<ReaderFacts> {
    let mut shop = part("crate:shop", &CRATE, "Cargo.toml");
    shop.outputs = vec![Output::Library];
    shop.folder = Some(folder("."));
    shop.own_files = strings(&["Cargo.toml", "src/lib.rs"]);
    shop.doc_comment = Some(Text {
        text: "\nThe shop. It sells.\n".to_owned(),
        place: Place::line("src/lib.rs", 1),
        last_line: 2,
    });
    let mut api = part("module:shop::api", &MODULE, "src/api.rs");
    api.parent = Some(name("crate:shop"));
    api.folder = Some(folder("src/api"));
    api.own_files = strings(&["src/api.rs"]);
    let mut inner = part("module:shop::api::inner", &MODULE, "src/api.rs");
    inner.parent = Some(name("module:shop::api"));
    inner.code = Place::line("src/api.rs", 3);
    inner.span = Some(Span {
        path: "src/api.rs".to_owned(),
        first_line: 3,
        last_line: 5,
    });
    let mut tools = part("crate:tools", &CRATE, "tools/Cargo.toml");
    tools.outputs = vec![Output::Binary];
    tools.folder = Some(folder("tools"));
    tools.own_files = strings(&["tools/Cargo.toml", "tools/src/main.rs"]);
    let uses = |from: &str, to: &str, fact: FactKind, place: Place| UsesFact {
        from: name(from),
        target: UsesTarget::Part(name(to)),
        fact,
        name: None,
        place,
    };
    let rust = Facts {
        parts: vec![tools, inner, api, shop],
        uses: vec![
            uses(
                "module:shop::api::inner",
                "module:shop::api",
                FactKind::Path,
                Place::line("src/api.rs", 4),
            ),
            uses(
                "crate:tools",
                "crate:shop",
                FactKind::CargoDependency,
                Place::line("tools/Cargo.toml", 7),
            ),
            uses(
                "crate:tools",
                "crate:shop",
                FactKind::UseLine,
                Place::line("tools/src/main.rs", 1),
            ),
        ],
        not_owned: strings(&["build.rs"]),
        not_looked_for: Vec::new(),
        served: Vec::new(),
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![part("d1:db", &D1, "wrangler.toml")],
        ..Facts::default()
    };
    vec![
        ReaderFacts {
            reader: ReaderId::Wrangler,
            facts: wrangler,
        },
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: rust,
        },
    ]
}

fn content(part: &str, files: &[(&str, String)], span: Option<String>) -> PartContent {
    PartContent {
        part: name(part),
        files: files
            .iter()
            .map(|(path, sha256)| FileHash {
                path: (*path).to_owned(),
                sha256: sha256.clone(),
            })
            .collect(),
        span,
    }
}

fn bytes_hash(path: &str) -> String {
    sha256_hex(format!("the bytes of {path}\n").as_bytes())
}

#[test]
fn the_map_data_of_the_facts() {
    let made = build_map(&tree(FILES), facts(), Some(&files())).expect("the map data");
    let map = &made.map;
    let names: Vec<&str> = map.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(
        names,
        [
            "crate:shop",
            "crate:tools",
            "d1:db",
            "module:shop::api",
            "module:shop::api::inner"
        ]
    );
    let files: Vec<Vec<String>> = map.parts.iter().map(|part| part.files.clone()).collect();
    assert_eq!(
        files,
        [
            strings(&["Cargo.toml", "src/lib.rs", "wrangler.toml"]),
            strings(&["tools/Cargo.toml", "tools/src/main.rs"]),
            Vec::new(),
            strings(&["src/api.rs", "src/api/extra.txt"]),
            Vec::new(),
        ]
    );
    let description = map.parts[0].description.as_ref().expect("a description");
    assert_eq!(description.summary, "The shop.");
    assert_eq!(
        description.doc_comment.as_ref().map(|t| t.text.as_str()),
        Some("The shop. It sells.")
    );
    assert_eq!(map.parts[3].description, None);
    assert_eq!(
        map.relations,
        [Relation {
            from: name("crate:tools"),
            to: name("crate:shop"),
            exact: true,
            found: vec![
                Found {
                    fact: FactKind::CargoDependency,
                    place: Place::line("tools/Cargo.toml", 7),
                    name: None
                },
                Found {
                    fact: FactKind::UseLine,
                    place: Place::line("tools/src/main.rs", 1),
                    name: None
                },
            ],
        }]
    );
    assert_eq!(map.not_looked_for.len(), 11);
    assert_eq!(map.check(), Ok(()));
}

#[test]
fn the_content_of_each_part() {
    let made = build_map(&tree(FILES), facts(), Some(&files())).expect("the map data");
    assert_eq!(
        made.contents,
        [
            content(
                "crate:shop",
                &[
                    ("Cargo.toml", bytes_hash("Cargo.toml")),
                    ("src/lib.rs", bytes_hash("src/lib.rs")),
                    ("wrangler.toml", bytes_hash("wrangler.toml")),
                ],
                None
            ),
            content(
                "crate:tools",
                &[
                    ("tools/Cargo.toml", bytes_hash("tools/Cargo.toml")),
                    ("tools/src/main.rs", bytes_hash("tools/src/main.rs")),
                ],
                None
            ),
            content("d1:db", &[], None),
            content(
                "module:shop::api",
                &[
                    ("src/api.rs", sha256_hex(b"//! The api.\npub fn f() {}\n")),
                    ("src/api/extra.txt", bytes_hash("src/api/extra.txt")),
                ],
                None
            ),
            content(
                "module:shop::api::inner",
                &[],
                Some(sha256_hex(b"mod inner {\n    fn g() {}\n}\n"))
            ),
        ]
    );
}

#[test]
fn the_same_facts_in_a_different_order_give_the_same_result() {
    let first = build_map(&tree(FILES), facts(), Some(&files())).expect("the map data");
    let mut shuffled = facts();
    shuffled.reverse();
    for reader in &mut shuffled {
        reader.facts.parts.reverse();
        reader.facts.uses.reverse();
    }
    let second = build_map(&tree(FILES), shuffled, Some(&files())).expect("the map data");
    assert_eq!(first, second);
    assert_eq!(first.map.to_json(), second.map.to_json());
}

#[test]
fn a_file_that_cannot_be_read_stops_the_core() {
    let mut files = files();
    files.0.remove("tools/src/main.rs");
    let result = build_map(&tree(FILES), facts(), Some(&files));
    let Err(CoreError::ReadFailed { path, .. }) = result else {
        panic!("a read error, not {result:?}");
    };
    assert_eq!(path, "tools/src/main.rs");
}

#[test]
fn a_failed_check_of_the_facts_stops_the_core() {
    let mut all = facts();
    all[1].facts.not_owned.push("none.rs".to_owned());
    let result = build_map(&tree(FILES), all, Some(&files()));
    assert!(
        matches!(result, Err(CoreError::Internal { .. })),
        "{result:?}"
    );
}

#[test]
fn map_data_that_breaks_a_rule_of_the_model_is_an_internal_error() {
    let mut all = facts();
    // A module with no parent passes the check of the facts, but not the
    // rules of the map data.
    all[1].facts.parts[2].parent = None;
    let result = build_map(&tree(FILES), all, Some(&files()));
    let Err(CoreError::Internal { message }) = result else {
        panic!("an internal error, not {result:?}");
    };
    assert!(message.contains("module:shop::api"), "{message}");
}

#[test]
fn a_file_that_a_part_names_is_not_left_out_by_another_reader() {
    let mut all = facts();
    all[0].facts.not_owned = strings(&["tools/src/main.rs", "notes.rs"]);
    let found = super::not_owned(&all);
    let claims = |path: &str| {
        let parts = all[1].facts.parts.iter();
        parts
            .flat_map(|part| &part.own_files)
            .any(|own| own == path)
    };
    assert!(claims("tools/src/main.rs"));
    assert!(!found.contains("tools/src/main.rs"));
    // Its own reader leaves the build script out, and no part has the notes.
    assert!(found.contains("build.rs") && found.contains("notes.rs"));
}
