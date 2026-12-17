//! The types of the reader boundary (03a): their order, the check of
//! unique stable names, and the errors.

use std::path::PathBuf;

use super::{Facts, PartFact, PartSharedName, Reader, SharedName, Tree, UsesFact, UsesTarget};
use crate::kind::PartKind;
use crate::map::{NotLookedFor, Place};
use crate::runner::{CommandRunner, ReaderError, RunError, RunOutput};
use crate::stable_name::{Folder, StableName};
use crate::tests::example::{CRATE, KV};
use crate::values::{FactKind, Program, ReaderId, SharedNameType, StoreKind};

fn name(text: &str) -> StableName {
    StableName::from_text(text)
}

fn part(stable_name: &str, code: &str) -> PartFact {
    PartFact::new(name(stable_name), &CRATE, "a", Place::file(code))
}

fn uses_part(from: &str, to: &str, fact: FactKind, path: &str, line: Option<u32>) -> UsesFact {
    UsesFact {
        from: name(from),
        target: UsesTarget::Part(name(to)),
        fact,
        name: None,
        place: Place {
            path: path.to_owned(),
            line,
        },
    }
}

fn uses_name(from: &str, kind: StoreKind, binding: &str, line: u32) -> UsesFact {
    UsesFact {
        from: name(from),
        target: UsesTarget::Shared(SharedName {
            name_type: SharedNameType::Binding,
            kind: kind.into(),
            name: binding.to_owned(),
        }),
        fact: FactKind::Binding,
        name: None,
        place: Place::line("src/lib.rs", line),
    }
}

#[test]
/// A fact sorts in the order of its table in the spec; a kind and a text
/// sort in byte order.
fn uses_sort_by_from_to_fact_and_place_then_the_shared_names() {
    let list = vec![
        uses_name("crate:b", StoreKind::Kv, "CACHE", 1),
        uses_name("crate:a", StoreKind::R2, "FILES", 1),
        uses_name("crate:a", StoreKind::D1, "DB", 9),
        uses_name("crate:a", StoreKind::D1, "DB", 2),
        uses_name("crate:a", StoreKind::DurableObject, "COUNTER", 1),
        uses_part(
            "crate:a",
            "crate:c",
            FactKind::UseLine,
            "src/lib.rs",
            Some(3),
        ),
        uses_part("crate:a", "crate:c", FactKind::Path, "src/lib.rs", Some(1)),
        uses_part(
            "crate:a",
            "crate:c",
            FactKind::CargoDependency,
            "Cargo.toml",
            Some(7),
        ),
        uses_part("crate:a", "crate:b", FactKind::Path, "src/b.rs", Some(1)),
        uses_part("crate:a", "crate:b", FactKind::Path, "src/a.rs", Some(4)),
        uses_part("crate:a", "crate:b", FactKind::Path, "src/a.rs", None),
    ];
    let mut facts = Facts {
        uses: list,
        ..Facts::default()
    };
    facts.sort();
    assert_eq!(
        facts.uses,
        [
            uses_part("crate:a", "crate:b", FactKind::Path, "src/a.rs", None),
            uses_part("crate:a", "crate:b", FactKind::Path, "src/a.rs", Some(4)),
            uses_part("crate:a", "crate:b", FactKind::Path, "src/b.rs", Some(1)),
            uses_part(
                "crate:a",
                "crate:c",
                FactKind::CargoDependency,
                "Cargo.toml",
                Some(7)
            ),
            uses_part(
                "crate:a",
                "crate:c",
                FactKind::UseLine,
                "src/lib.rs",
                Some(3)
            ),
            uses_part("crate:a", "crate:c", FactKind::Path, "src/lib.rs", Some(1)),
            uses_name("crate:a", StoreKind::D1, "DB", 2),
            uses_name("crate:a", StoreKind::D1, "DB", 9),
            uses_name("crate:a", StoreKind::DurableObject, "COUNTER", 1),
            uses_name("crate:a", StoreKind::R2, "FILES", 1),
            uses_name("crate:b", StoreKind::Kv, "CACHE", 1),
        ]
    );
}

#[test]
fn facts_sort_each_list_and_each_list_of_a_part() {
    let shared = |kind: StoreKind, binding: &str, path: &str, line| PartSharedName {
        name_type: SharedNameType::Binding,
        kind: kind.into(),
        name: binding.to_owned(),
        place: Place::line(path, line),
    };
    let mut store = PartFact::new(name("kv:CACHE"), &KV, "CACHE", Place::line("w.toml", 3));
    store.shared_names = vec![
        shared(StoreKind::Kv, "CACHE", "w.toml", 3),
        shared(StoreKind::Kv, "CACHE", "a/w.toml", 8),
        shared(StoreKind::Kv, "A", "w.toml", 9),
    ];
    let mut code = part("crate:a", "src/lib.rs");
    code.tags = vec!["tokio".to_owned(), "axum".to_owned()];
    code.own_files = vec!["src/lib.rs".to_owned(), "Cargo.toml".to_owned()];
    let entry = |text: &str| NotLookedFor {
        text: text.to_owned(),
        place: None,
    };
    let mut facts = Facts {
        parts: vec![store, code],
        uses: Vec::new(),
        not_owned: vec!["tests/b.rs".to_owned(), "build.rs".to_owned()],
        not_looked_for: vec![
            entry("routes of worker::Router"),
            entry("Rust code inside macro calls"),
        ],
        served: Vec::new(),
        ..Facts::default()
    };
    facts.sort();
    let names: Vec<&str> = facts.parts.iter().map(|part| part.name.as_str()).collect();
    assert_eq!(names, ["crate:a", "kv:CACHE"]);
    assert_eq!(facts.parts[0].tags, ["axum", "tokio"]);
    assert_eq!(facts.parts[0].own_files, ["Cargo.toml", "src/lib.rs"]);
    assert_eq!(
        facts.parts[1].shared_names,
        [
            shared(StoreKind::Kv, "A", "w.toml", 9),
            shared(StoreKind::Kv, "CACHE", "a/w.toml", 8),
            shared(StoreKind::Kv, "CACHE", "w.toml", 3),
        ]
    );
    assert_eq!(facts.not_owned, ["build.rs", "tests/b.rs"]);
    assert_eq!(
        facts.not_looked_for,
        [
            entry("Rust code inside macro calls"),
            entry("routes of worker::Router")
        ]
    );
}

#[test]
fn unique_stable_names_pass() {
    let facts = Facts {
        parts: vec![
            part("crate:a", "a/src/lib.rs"),
            part("crate:b", "b/src/lib.rs"),
        ],
        ..Facts::default()
    };
    assert_eq!(facts.check_unique_names(), Ok(()));
}

#[test]
fn two_parts_with_the_same_stable_name_give_same_stable_name() {
    let facts = Facts {
        parts: vec![
            part("crate:x", "b/src/lib.rs"),
            part("crate:a", "a/src/lib.rs"),
            part("crate:x", "a~b/src/lib.rs"),
        ],
        ..Facts::default()
    };
    assert_eq!(
        facts.check_unique_names(),
        Err(ReaderError::SameStableName {
            name: name("crate:x"),
            places: vec![Place::file("a~b/src/lib.rs"), Place::file("b/src/lib.rs")],
        })
    );
}

#[test]
fn a_run_error_becomes_a_reader_error() {
    let folder = Folder::new("tools/sync").expect("a folder");
    assert_eq!(
        ReaderError::from_run(
            RunError::MissingCommand {
                command: Program::Go
            },
            "tools/sync/go.mod"
        ),
        ReaderError::MissingCommand {
            command: Program::Go,
            needed_for: "tools/sync/go.mod".to_owned(),
        }
    );
    let message = "\"go list\" did not stop in 60 seconds".to_owned();
    assert_eq!(
        ReaderError::from_run(
            RunError::CommandFailed {
                command: "go list".to_owned(),
                folder: folder.clone(),
                message: message.clone(),
            },
            "tools/sync/go.mod"
        ),
        ReaderError::CommandFailed {
            command: "go list".to_owned(),
            folder,
            message,
        }
    );
    assert_eq!(
        ReaderError::from_run(
            RunError::Internal {
                message: "forbidden argument -export for go list".to_owned()
            },
            "go.mod"
        ),
        ReaderError::Internal {
            message: "forbidden argument -export for go list".to_owned()
        }
    );
}

/// A runner that answers each run with fixed output.
struct FixedRunner;

impl CommandRunner for FixedRunner {
    fn run(&self, program: Program, args: &[&str], folder: &Folder) -> Result<RunOutput, RunError> {
        Ok(RunOutput {
            stdout: format!("{program} {} in {folder}", args.join(" ")).into_bytes(),
            stderr: Vec::new(),
            success: true,
        })
    }
}

/// A reader that gives one crate for each `Cargo.toml` of the tree.
struct OneCrateReader;

impl Reader for OneCrateReader {
    fn id(&self) -> ReaderId {
        ReaderId::Rust
    }

    fn kinds(&self) -> &'static [PartKind] {
        &[CRATE]
    }

    fn recognises(&self, files: &[String]) -> bool {
        files.iter().any(|file| file == "Cargo.toml")
    }

    fn read(&self, tree: &Tree, run: &dyn CommandRunner) -> Result<Facts, ReaderError> {
        let output = run
            .run(Program::Cargo, &["metadata"], &Folder::root())
            .map_err(|error| ReaderError::from_run(error, "Cargo.toml"))?;
        let label = String::from_utf8_lossy(&output.stdout).into_owned();
        let mut crate_part = part("crate:a", "src/lib.rs");
        crate_part.label = label;
        crate_part.own_files = tree.files.clone();
        Ok(Facts {
            parts: vec![crate_part],
            ..Facts::default()
        })
    }
}

#[test]
fn a_reader_runs_through_the_boundary_from_threads() {
    let readers: Vec<Box<dyn Reader>> = vec![Box::new(OneCrateReader)];
    let tree = Tree {
        root: PathBuf::from("/tmp/a"),
        files: vec!["Cargo.toml".to_owned(), "src/lib.rs".to_owned()],
    };
    let runner = FixedRunner;
    let results: Vec<Result<Facts, ReaderError>> = std::thread::scope(|scope| {
        let handles: Vec<_> = readers
            .iter()
            .filter(|reader| reader.recognises(&tree.files))
            .map(|reader| scope.spawn(|| reader.read(&tree, &runner)))
            .collect();
        handles
            .into_iter()
            .map(|handle| handle.join().expect("the reader thread ends"))
            .collect()
    });
    let facts = results[0].as_ref().expect("facts");
    assert_eq!(facts.parts[0].label, "cargo metadata in .");
    assert_eq!(facts.parts[0].own_files, tree.files);
    assert_eq!(readers[0].id(), ReaderId::Rust);
}
