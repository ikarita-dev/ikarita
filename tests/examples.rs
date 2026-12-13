//! The example repositories (03b, 16b): each folder of
//! `testdata/examples/` is run as `ikarita map` runs it, with no git, two
//! times, and compared with its expected files. With
//! `IKARITA_UPDATE_EXAMPLES=1` the test writes each result over its
//! expected file.

#[path = "../src/errors.rs"]
mod errors;
#[path = "examples/harness.rs"]
mod harness;
#[path = "examples/messages.rs"]
mod messages;
#[path = "../src/readers.rs"]
mod readers;

use std::path::Path;

use ikarita_model::{CommandRunner, Folder, Program, Reader, RunError, RunOutput};

/// A stand-in for the command runner of `ikarita-exec` (build step 3),
/// which this branch does not have yet: the merge of the two steps puts
/// that runner here. No reader of this step runs a command.
struct NoRunner;

impl CommandRunner for NoRunner {
    fn run(&self, program: Program, _: &[&str], _: &Folder) -> Result<RunOutput, RunError> {
        Err(RunError::Internal {
            message: format!("no command runner in this test yet ({program})"),
        })
    }
}

#[test]
fn each_example_gives_its_expected_files() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples");
    let update = std::env::var_os("IKARITA_UPDATE_EXAMPLES").is_some_and(|value| value == "1");
    let readers = readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let run = harness::Run {
        readers: &readers,
        runner: &NoRunner,
        update,
    };
    let failures = harness::check_folder(&folder, &run);
    assert!(failures.is_empty(), "{}", failures.join("\n\n"));
}
