//! The run of the readers (07a, "The run").

use ikarita_model::{Facts, PartKind, Reader, ReaderError, ReaderId};

use super::run_readers;
use crate::error::CoreError;
use crate::tests::kinds::{CRATE, D1, GO_MODULE, KINDS};
use crate::tests::{NoCommands, StandIn, part, tree};

fn facts_with(stable_name: &str, kind: &PartKind) -> Facts {
    Facts {
        parts: vec![part(stable_name, kind, "Cargo.toml")],
        ..Facts::default()
    }
}

fn broken(path: &str) -> ReaderError {
    ReaderError::BrokenManifest {
        path: path.to_owned(),
        line: None,
        message: "broken".to_owned(),
    }
}

#[test]
fn no_reader_that_recognises_a_file_is_nothing_to_map() {
    let rust = StandIn::new(ReaderId::Rust, false, Ok(Facts::default()));
    let go = StandIn::new(ReaderId::Go, false, Ok(Facts::default()));
    let readers: [&dyn Reader; 2] = [&rust, &go];
    let result = run_readers(&tree(&["README.md"]), &readers, &NoCommands);
    assert_eq!(result, Err(CoreError::NothingToMap));
    assert_eq!((rust.reads(), go.reads()), (0, 0));
    assert_eq!(
        run_readers(&tree(&["README.md"]), &[], &NoCommands),
        Err(CoreError::NothingToMap)
    );
}

#[test]
fn only_a_reader_that_recognises_files_is_read() {
    let rust = StandIn::new(ReaderId::Rust, true, Ok(facts_with("crate:a", &CRATE)));
    let go = StandIn::new(ReaderId::Go, false, Ok(Facts::default()));
    let readers: [&dyn Reader; 2] = [&rust, &go];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands).expect("facts");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].reader, ReaderId::Rust);
    assert_eq!(result[0].facts, facts_with("crate:a", &CRATE));
    assert_eq!((rust.reads(), go.reads()), (1, 0));
}

/// 19d, need 12: a reader that recognises a file and gives no part and no
/// entry, as the TypeScript and JavaScript reader with only a linter.
#[test]
fn readers_with_no_part_and_no_entry_are_nothing_to_map() {
    let js = StandIn::new(ReaderId::Js, true, Ok(Facts::default()));
    let readers: [&dyn Reader; 1] = [&js];
    let result = run_readers(&tree(&["package.json"]), &readers, &NoCommands);
    assert!(matches!(result, Err(CoreError::NothingToMap)));
}

#[test]
fn the_facts_are_in_reader_order_whatever_the_order_of_the_list() {
    let wrangler = StandIn::new(ReaderId::Wrangler, true, Ok(Facts::default()));
    let rust = StandIn::new(ReaderId::Rust, true, Ok(facts_with("crate:a", &CRATE)));
    let go = StandIn::new(ReaderId::Go, true, Ok(Facts::default()));
    let readers: [&dyn Reader; 3] = [&wrangler, &go, &rust];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands).expect("facts");
    let order: Vec<ReaderId> = result.iter().map(|facts| facts.reader).collect();
    assert_eq!(order, [ReaderId::Rust, ReaderId::Go, ReaderId::Wrangler]);
}

#[test]
fn the_error_of_the_first_reader_in_reader_order_is_reported() {
    let rust = StandIn::new(ReaderId::Rust, true, Ok(Facts::default()));
    let go = StandIn::new(ReaderId::Go, true, Err(broken("go.mod")));
    let wrangler = StandIn::new(ReaderId::Wrangler, true, Err(broken("wrangler.toml")));
    let readers: [&dyn Reader; 3] = [&wrangler, &rust, &go];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands);
    assert_eq!(
        result,
        Err(CoreError::Reader {
            reader: ReaderId::Go,
            error: broken("go.mod"),
        })
    );
    // Each reader that recognises files ran to its end.
    assert_eq!((rust.reads(), go.reads(), wrangler.reads()), (1, 1, 1));
}

#[test]
fn a_kind_that_the_reader_does_not_declare_is_an_internal_error() {
    let stranger = PartKind::new("gem", ikarita_model::Role::App, "gem");
    let other_role = PartKind::new(CRATE.value, ikarita_model::Role::Job, "crate");
    for (name, kind) in [("gem:a", stranger), ("crate:a", other_role)] {
        let rust = StandIn::new(ReaderId::Rust, true, Ok(facts_with(name, &kind)));
        let result = run_readers(&tree(&["Cargo.toml"]), &[&rust], &NoCommands);
        let Err(CoreError::Internal { message }) = result else {
            panic!("an internal error, not {result:?}");
        };
        assert!(message.starts_with("the reader rust gave "), "{message}");
        assert!(message.contains(name), "{message}");
    }
}

#[test]
fn a_part_with_the_kind_or_the_name_of_a_folder_is_an_internal_error() {
    let rust = StandIn::new(ReaderId::Rust, true, Ok(facts_with("dir:crates", &CRATE)));
    let result = run_readers(&tree(&["Cargo.toml"]), &[&rust], &NoCommands);
    let Err(CoreError::Internal { message }) = result else {
        panic!("an internal error, not {result:?}");
    };
    assert!(message.contains("dir:crates"), "{message}");
}

/// A reader that declares the kinds of the catalog join (21a).
struct Services;

const SERVICE: PartKind = PartKind::new("service", ikarita_model::Role::Outside, "service");
const DATABASE: PartKind = PartKind::new("database", ikarita_model::Role::Data, "database");

impl Reader for Services {
    fn id(&self) -> ReaderId {
        ReaderId::Js
    }
    fn kinds(&self) -> &'static [PartKind] {
        &[SERVICE, DATABASE]
    }
    fn recognises(&self, _: &[String]) -> bool {
        true
    }
    fn read(
        &self,
        _: &ikarita_model::Tree,
        _: &dyn ikarita_model::CommandRunner,
    ) -> Result<Facts, ReaderError> {
        let mut facts = facts_with("service:stripe", &SERVICE);
        facts
            .parts
            .push(part("database:sqlite", &DATABASE, "Cargo.toml"));
        Ok(facts)
    }
}

#[test]
fn a_part_with_a_kind_of_the_catalog_join_is_an_internal_error_also_when_declared() {
    let result = run_readers(&tree(&["Cargo.toml"]), &[&Services], &NoCommands);
    let Err(CoreError::Internal { message }) = result else {
        panic!("an internal error, not {result:?}");
    };
    assert!(
        message.contains("belongs to a join of the core"),
        "{message}"
    );
}

struct Panics;

impl Reader for Panics {
    fn id(&self) -> ReaderId {
        ReaderId::Go
    }
    fn kinds(&self) -> &'static [PartKind] {
        KINDS
    }
    fn recognises(&self, _: &[String]) -> bool {
        true
    }
    fn read(
        &self,
        _: &ikarita_model::Tree,
        _: &dyn ikarita_model::CommandRunner,
    ) -> Result<Facts, ReaderError> {
        panic!("a defect of the stand-in reader");
    }
}

#[test]
fn a_reader_that_panics_is_an_internal_error() {
    let rust = StandIn::new(ReaderId::Rust, true, Ok(Facts::default()));
    let readers: [&dyn Reader; 2] = [&rust, &Panics];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands);
    let Err(CoreError::Internal { message }) = result else {
        panic!("an internal error, not {result:?}");
    };
    assert!(message.contains("go"), "{message}");
}

/// A reader that panics in `recognises`.
struct PanicsInRecognises;

impl Reader for PanicsInRecognises {
    fn id(&self) -> ReaderId {
        ReaderId::Wrangler
    }
    fn kinds(&self) -> &'static [PartKind] {
        KINDS
    }
    fn recognises(&self, _: &[String]) -> bool {
        panic!("a defect of the stand-in reader");
    }
    fn read(
        &self,
        _: &ikarita_model::Tree,
        _: &dyn ikarita_model::CommandRunner,
    ) -> Result<Facts, ReaderError> {
        Ok(Facts::default())
    }
}

#[test]
fn a_reader_that_panics_in_recognises_is_an_internal_error() {
    let rust = StandIn::new(ReaderId::Rust, true, Ok(Facts::default()));
    let readers: [&dyn Reader; 2] = [&rust, &PanicsInRecognises];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands);
    let Err(CoreError::Internal { message }) = result else {
        panic!("an internal error, not {result:?}");
    };
    assert!(message.contains("wrangler"), "{message}");
}

/// A reader that waits on a barrier, so that it ends only when each
/// reader of the barrier runs at the same time; it can then wait more.
struct Waits {
    id: ReaderId,
    barrier: std::sync::Arc<std::sync::Barrier>,
    delay: std::time::Duration,
}

impl Reader for Waits {
    fn id(&self) -> ReaderId {
        self.id
    }
    fn kinds(&self) -> &'static [PartKind] {
        KINDS
    }
    fn recognises(&self, _: &[String]) -> bool {
        true
    }
    fn read(
        &self,
        _: &ikarita_model::Tree,
        _: &dyn ikarita_model::CommandRunner,
    ) -> Result<Facts, ReaderError> {
        self.barrier.wait();
        std::thread::sleep(self.delay);
        let kind = match self.id {
            ReaderId::Rust => &CRATE,
            ReaderId::Go => &GO_MODULE,
            ReaderId::Wrangler
            | ReaderId::Js
            | ReaderId::Ruby
            | ReaderId::Php
            | ReaderId::Python => &D1,
        };
        Ok(facts_with(&format!("{}:x", kind.value), kind))
    }
}

fn waiting(delays: [u64; 2]) -> Vec<crate::run::ReaderFacts> {
    let barrier = std::sync::Arc::new(std::sync::Barrier::new(2));
    let rust = Waits {
        id: ReaderId::Rust,
        barrier: barrier.clone(),
        delay: std::time::Duration::from_millis(delays[0]),
    };
    let go = Waits {
        id: ReaderId::Go,
        barrier,
        delay: std::time::Duration::from_millis(delays[1]),
    };
    let readers: [&dyn Reader; 2] = [&rust, &go];
    run_readers(&tree(&["Cargo.toml", "go.mod"]), &readers, &NoCommands).expect("facts")
}

#[test]
fn the_readers_run_at_the_same_time_and_the_order_of_their_end_does_not_count() {
    // With one reader after the other, the first would wait for ever on
    // the barrier.
    let rust_last = waiting([50, 0]);
    let go_last = waiting([0, 50]);
    assert_eq!(rust_last, go_last);
    let order: Vec<ReaderId> = rust_last.iter().map(|facts| facts.reader).collect();
    assert_eq!(order, [ReaderId::Rust, ReaderId::Go]);
}
