//! A missing `go` (03d, "A missing command"; 05a, "When go is missing"):
//! the readers and the core run with a `PATH` that has no `go`, so the
//! tool stops with the message of `missing-command` and makes no map.

use std::path::Path;

use ikarita_core::map_tree;
use ikarita_exec::LanguageRunner;
use ikarita_model::{Reader, Tree};

use ikarita::errors::ErrorMessage;

#[test]
fn a_path_with_no_go_stops_with_the_message_of_a_missing_command() {
    let root =
        Path::new(env!("CARGO_MANIFEST_DIR")).join("testdata/examples/go-nested-modules/repo");
    let tree = Tree {
        root: root.clone(),
        files: vec!["garden.go".to_owned(), "go.mod".to_owned()],
    };
    // A PATH with one absolute folder that has no program `go`.
    let empty = root.join("config");
    let runner = LanguageRunner::with_path(&root, Some(empty.into_os_string()))
        .expect("a runner for the example");
    let readers = ikarita::readers::readers();
    let readers: Vec<&dyn Reader> = readers.iter().map(AsRef::as_ref).collect();
    let error = match map_tree(&tree, &readers, &runner) {
        Ok(_) => panic!("a map was made with no go"),
        Err(error) => error,
    };
    let message = ErrorMessage::of_core(&error);
    assert_eq!(message.code, "missing-command");
    assert_eq!(
        message.standard_error(),
        format!(
            "{}: the command \"go\" is needed for go.mod and was not found. Install Go from https://go.dev/dl, then run the command again.\n",
            ikarita_model::NAME
        )
    );
}
