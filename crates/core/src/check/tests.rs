//! The check of the facts (03a, "The core checks the facts"): each
//! internal error.

use ikarita_model::{
    EntryPoint, FactKind, Facts, Interface, Kind, NotLookedFor, Page, PartSharedName, Place,
    ReaderId, SharedName, SharedNameType, Span, StoreKind, Text, UsesFact, UsesTarget,
};

use super::check_facts;
use crate::error::CoreError;
use crate::run::ReaderFacts;
use crate::tests::{name, part, tree};

const FILES: &[&str] = &[
    "Cargo.toml",
    "src/lib.rs",
    "src/a.rs",
    "go.mod",
    "x/x.go",
    "wrangler.toml",
];

/// Valid facts of the three readers.
fn valid() -> Vec<ReaderFacts> {
    let mut module = part("module:a::a", Kind::Module, "src/a.rs");
    module.parent = Some(name("crate:a"));
    let mut inside = part("module:a::a::b", Kind::Module, "src/a.rs");
    inside.parent = Some(name("module:a::a"));
    inside.code = Place::line("src/a.rs", 3);
    inside.span = Some(Span {
        path: "src/a.rs".to_owned(),
        first_line: 3,
        last_line: 5,
    });
    let mut package = part("go-package:x", Kind::GoPackage, "x/x.go");
    package.parent = Some(name("go-module:."));
    let mut store = part("d1:db", Kind::D1, "wrangler.toml");
    store.shared_names.push(PartSharedName {
        name_type: SharedNameType::Binding,
        kind: StoreKind::D1,
        name: "DB".to_owned(),
        place: Place::line("wrangler.toml", 3),
    });
    let rust = Facts {
        parts: vec![part("crate:a", Kind::Crate, "Cargo.toml"), module, inside],
        uses: vec![
            uses(
                "module:a::a",
                UsesTarget::Part(name("crate:a")),
                FactKind::Path,
            ),
            uses("crate:a", binding("DB"), FactKind::Binding),
        ],
        not_owned: vec!["src/lib.rs".to_owned()],
        not_looked_for: vec![NotLookedFor {
            text: "files with a syntax error".to_owned(),
            place: Some(Place::file("src/a.rs")),
        }],
    };
    let go = Facts {
        parts: vec![part("go-module:.", Kind::GoModule, "go.mod"), package],
        ..Facts::default()
    };
    let wrangler = Facts {
        parts: vec![store],
        ..Facts::default()
    };
    vec![
        ReaderFacts {
            reader: ReaderId::Rust,
            facts: rust,
        },
        ReaderFacts {
            reader: ReaderId::Go,
            facts: go,
        },
        ReaderFacts {
            reader: ReaderId::Wrangler,
            facts: wrangler,
        },
    ]
}

fn uses(from: &str, target: UsesTarget, fact: FactKind) -> UsesFact {
    UsesFact {
        from: name(from),
        target,
        fact,
        place: Place::line("src/a.rs", 1),
    }
}

fn binding(text: &str) -> UsesTarget {
    UsesTarget::Shared(SharedName {
        name_type: SharedNameType::Binding,
        kind: StoreKind::D1,
        name: text.to_owned(),
    })
}

/// Changes the valid facts of one reader, and gives the message of the
/// internal error that the check finds.
fn defect(reader: usize, change: impl FnOnce(&mut Facts)) -> String {
    let mut all = valid();
    change(&mut all[reader].facts);
    match check_facts(&tree(FILES), &all) {
        Err(CoreError::Internal { message }) => message,
        other => panic!("an internal error, not {other:?}"),
    }
}

const RUST: usize = 0;
const GO: usize = 1;
const WRANGLER: usize = 2;

#[test]
fn valid_facts_pass() {
    assert_eq!(check_facts(&tree(FILES), &valid()), Ok(()));
}

#[test]
fn a_stable_name_that_two_readers_give() {
    let message = defect(GO, |facts| {
        facts.parts.push(part("crate:a", Kind::Crate, "go.mod"));
    });
    assert!(message.starts_with("the reader go gave "), "{message}");
    assert!(message.contains("crate:a"), "{message}");
}

#[test]
fn a_stable_name_that_one_reader_gives_two_times() {
    let message = defect(RUST, |facts| {
        facts.parts.push(part("crate:a", Kind::Crate, "Cargo.toml"));
    });
    assert_eq!(
        message,
        "the reader rust gave the stable name crate:a two times"
    );
}

#[test]
fn a_kind_that_is_not_a_kind_of_the_reader() {
    let message = defect(GO, |facts| {
        facts.parts.push(part("crate:b", Kind::Crate, "go.mod"));
    });
    assert!(message.starts_with("the reader go gave "), "{message}");
    assert!(message.contains("crate"), "{message}");
}

#[test]
fn a_parent_that_is_not_a_part() {
    let message = defect(RUST, |facts| {
        facts.parts[1].parent = Some(name("crate:none"));
    });
    assert!(message.contains("crate:none"), "{message}");
}

#[test]
fn a_parent_that_cannot_contain_the_part() {
    defect(RUST, |facts| {
        facts.parts[0].parent = Some(name("module:a::a"))
    });
    defect(GO, |facts| {
        facts.parts[1].parent = Some(name("go-package:x"))
    });
}

#[test]
fn a_use_whose_from_or_to_is_not_a_part() {
    let from = defect(RUST, |facts| facts.uses[0].from = name("crate:none"));
    assert!(from.contains("crate:none"), "{from}");
    let to = defect(RUST, |facts| {
        facts.uses[0].target = UsesTarget::Part(name("crate:none"));
    });
    assert!(to.contains("crate:none"), "{to}");
    // A part of a different reader is not a part that a reader can name.
    defect(RUST, |facts| {
        facts.uses[0].target = UsesTarget::Part(name("go-module:."));
    });
}

#[test]
fn a_span_on_a_part_that_is_not_a_module_written_inside_a_file() {
    let span = Span {
        path: "Cargo.toml".to_owned(),
        first_line: 1,
        last_line: 1,
    };
    let on_crate = span.clone();
    defect(RUST, |facts| facts.parts[0].span = Some(on_crate));
    // A module in its own file has no line in its code.
    defect(RUST, |facts| facts.parts[1].span = Some(span));
}

#[test]
fn a_shared_name_on_a_part_that_is_not_a_data_store() {
    let message = defect(RUST, |facts| {
        let shared = valid()[WRANGLER].facts.parts[0].shared_names[0].clone();
        facts.parts[0].shared_names.push(shared);
    });
    assert!(message.contains("crate:a"), "{message}");
}

#[test]
fn a_shared_name_whose_kind_is_not_the_kind_of_its_part() {
    defect(WRANGLER, |facts| {
        facts.parts[0].shared_names[0].kind = StoreKind::Kv;
    });
}

#[test]
fn a_fact_that_the_reader_cannot_give() {
    for fact in [FactKind::CargoDependency, FactKind::UseLine, FactKind::Path] {
        defect(GO, |facts| {
            facts.uses.push(uses(
                "go-package:x",
                UsesTarget::Part(name("go-module:.")),
                fact,
            ));
        });
    }
    defect(RUST, |facts| facts.uses[0].fact = FactKind::GoImport);
    // binding only with toName, and toName only with binding.
    defect(RUST, |facts| facts.uses[0].fact = FactKind::Binding);
    defect(RUST, |facts| facts.uses[1].fact = FactKind::Path);
}

/// A change of the facts of one reader.
type Change = Box<dyn FnOnce(&mut Facts)>;

#[test]
fn a_path_that_is_not_in_the_list_of_files() {
    let text = |path: &str| Text {
        text: "A text.".to_owned(),
        place: Place::line(path, 1),
        last_line: 1,
    };
    let entry = EntryPoint {
        interface: Interface::Rest,
        label: "GET /".to_owned(),
        pattern: "axum".to_owned(),
        place: Place::line("src/none.rs", 1),
    };
    let page = Page {
        label: "pages/a.html".to_owned(),
        pattern: "askama".to_owned(),
        place: Place::line("src/none.rs", 1),
    };
    let changes: Vec<(usize, Change)> = vec![
        (
            RUST,
            Box::new(|f| f.parts[0].code = Place::file("src/none.rs")),
        ),
        (
            RUST,
            Box::new(|f| {
                f.parts[2]
                    .span
                    .as_mut()
                    .map(|s| s.path = "src/none.rs".into())
                    .unwrap_or(())
            }),
        ),
        (
            RUST,
            Box::new(|f| f.parts[0].own_files.push("src/none.rs".into())),
        ),
        (RUST, Box::new(|f| f.not_owned.push("src/none.rs".into()))),
        (
            RUST,
            Box::new(move |f| f.parts[0].doc_comment = Some(text("src/none.rs"))),
        ),
        (
            RUST,
            Box::new(|f| {
                f.parts[0].cargo_description = Some(Text {
                    text: "A.".into(),
                    place: Place::line("none/Cargo.toml", 1),
                    last_line: 1,
                })
            }),
        ),
        (RUST, Box::new(move |f| f.parts[0].entry_points.push(entry))),
        (RUST, Box::new(move |f| f.parts[0].pages.push(page))),
        (
            RUST,
            Box::new(|f| f.uses[0].place = Place::line("src/none.rs", 2)),
        ),
        (
            WRANGLER,
            Box::new(|f| f.parts[0].shared_names[0].place = Place::line("none.toml", 3)),
        ),
        (
            RUST,
            Box::new(|f| f.not_looked_for[0].place = Some(Place::file("src/none.rs"))),
        ),
    ];
    for (reader, change) in changes {
        let message = defect(reader, change);
        assert!(message.contains("none"), "{message}");
        assert!(message.contains("not in the list of files"), "{message}");
    }
}

#[test]
fn a_folder_is_not_checked_against_the_list_of_files() {
    let mut all = valid();
    all[RUST].facts.parts[0].folder = Some(crate::tests::folder("src"));
    assert_eq!(check_facts(&tree(FILES), &all), Ok(()));
}
