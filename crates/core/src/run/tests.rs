//! The run of the readers (07a, "The run").

use ikarita_model::{Facts, Kind, Reader, ReaderError, ReaderId};

use super::run_readers;
use crate::error::CoreError;
use crate::tests::{NoCommands, StandIn, part, tree};

fn facts_with(stable_name: &str, kind: Kind) -> Facts {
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
    let rust = StandIn::new(ReaderId::Rust, true, Ok(facts_with("crate:a", Kind::Crate)));
    let go = StandIn::new(ReaderId::Go, false, Ok(Facts::default()));
    let readers: [&dyn Reader; 2] = [&rust, &go];
    let result = run_readers(&tree(&["Cargo.toml"]), &readers, &NoCommands).expect("facts");
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].reader, ReaderId::Rust);
    assert_eq!(result[0].facts, facts_with("crate:a", Kind::Crate));
    assert_eq!((rust.reads(), go.reads()), (1, 0));
}

#[test]
fn the_facts_are_in_reader_order_whatever_the_order_of_the_list() {
    let wrangler = StandIn::new(ReaderId::Wrangler, true, Ok(Facts::default()));
    let rust = StandIn::new(ReaderId::Rust, true, Ok(Facts::default()));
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

struct Panics;

impl Reader for Panics {
    fn id(&self) -> ReaderId {
        ReaderId::Go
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
