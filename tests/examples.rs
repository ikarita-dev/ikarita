//! The example repositories (03b, 16b): each folder of
//! `testdata/examples/` is run as `ikarita map` runs it, with no git, two
//! times, and compared with its expected files. With
//! `IKARITA_UPDATE_EXAMPLES=1` the test writes each result over its
//! expected file that exists, and with `=new` also each expected file that
//! does not exist yet.

/// The modules of this test, in the folder `tests/examples/`.
mod examples {
    pub mod harness;
}

use examples::harness;

use std::ffi::OsString;
use std::path::Path;

use ikarita::errors::ErrorMessage;
use ikarita_core::map_tree;
use ikarita_exec::LanguageRunner;
use ikarita_model::{NAME, Reader};

#[test]
fn each_example_gives_its_expected_files() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let variable = std::env::var("IKARITA_UPDATE_EXAMPLES").ok();
    let update = harness::Update::from_variable(variable.as_deref());
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let run = harness::Run {
        readers: &readers,
        update,
    };
    let failures = harness::check_folder(&folder, &run);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}

/// The test with no `cargo` (03d, "A missing command"): a `PATH` with no
/// `cargo` stops the run with the message of `missing-command`, and no map
/// is made.
#[test]
fn a_path_with_no_cargo_stops_with_no_map() {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples/rust-one-crate/repo");
    let tree = harness::tree_of_folder(&repo).expect("the example can be read");
    let runner = LanguageRunner::with_path(&tree.root, Some(OsString::new()))
        .expect("a runner for the example");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let Err(error) = map_tree(&tree, &readers, &runner) else {
        panic!("the run made a map with no cargo");
    };
    assert_eq!(
        ErrorMessage::of_core(&error).standard_error(),
        format!(
            "{NAME}: the command \"cargo\" is needed for Cargo.toml and was not found. Install Rust from https://rustup.rs, then run the command again.\n"
        )
    );
}
