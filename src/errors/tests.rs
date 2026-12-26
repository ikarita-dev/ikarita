//! The messages of the errors that stop the core (10d), which
//! `expected/error.txt` of an example holds.

use ikarita_core::CoreError;
use ikarita_model::{Folder, NAME, Place, Program, ReaderError, ReaderId, StableName};

use super::ErrorMessage;

fn reader(error: ReaderError) -> ErrorMessage {
    ErrorMessage::of_core(&CoreError::Reader {
        reader: ReaderId::Rust,
        error,
    })
}

fn broken(path: &str, line: Option<u32>, message: &str) -> ErrorMessage {
    reader(ReaderError::BrokenManifest {
        path: path.to_owned(),
        line,
        message: message.to_owned(),
    })
}

#[test]
fn nothing_to_map() {
    let message = ErrorMessage::of_core(&CoreError::NothingToMap);
    assert_eq!(message.code, "nothing-to-map");
    assert!(message.details.is_empty());
    assert!(message.message.ends_with(&format!(
        ". {NAME} v0 maps Rust, Go, TypeScript, JavaScript, Ruby, PHP and Python code."
    )));
}

#[test]
fn missing_command() {
    let message = reader(ReaderError::MissingCommand {
        command: Program::Go,
        needed_for: "tools/go.mod".to_owned(),
    });
    assert_eq!(message.code, "missing-command");
    assert_eq!(
        message.message,
        "the command \"go\" is needed for tools/go.mod and was not found. Install Go from https://go.dev/dl, then run the command again."
    );
}

#[test]
fn broken_manifest_by_file() {
    let go = broken("go.mod", None, "go: errors parsing go.mod");
    assert_eq!(
        go.message,
        "go.mod: \"go list -m\" refused it. Repair the file, then run the command again."
    );
    assert_eq!(go.details, ["go: errors parsing go.mod"]);
    let wrangler = broken("w/wrangler.toml", Some(4), "the binding is not a text");
    assert_eq!(
        wrangler.message,
        "w/wrangler.toml:4: the binding is not a text. Repair the file, then run the command again."
    );
    let no_line = broken("wrangler.json", None, "it is not valid JSON");
    assert!(
        no_line
            .message
            .starts_with("wrangler.json: it is not valid JSON.")
    );
}

#[test]
fn command_failed() {
    let message = reader(ReaderError::CommandFailed {
        command: "go list".to_owned(),
        folder: Folder::root(),
        message: "\"go list\" did not stop in 60 seconds\nmore".to_owned(),
    });
    assert_eq!(
        message.message,
        "\"go list\" failed in the root of the repository: \"go list\" did not stop in 60 seconds. Run the command again; if it fails again, run \"go list\" in that folder to see why."
    );
    assert_eq!(message.details, ["more"]);
}

#[test]
fn same_stable_name() {
    let message = reader(ReaderError::SameStableName {
        name: StableName::from_text("crate:a"),
        places: vec![
            Place::file("a/Cargo.toml"),
            Place::file("b/Cargo.toml"),
            Place::line("c/x.toml", 3),
        ],
    });
    assert_eq!(
        message.message,
        "two parts have the stable name crate:a: a/Cargo.toml, b/Cargo.toml and c/x.toml:3. Rename the folder or the file of one of them, then run the command again."
    );
}

#[test]
fn internal() {
    let message = ErrorMessage::of_core(&CoreError::Internal {
        message: "the reader go gave a defect".to_owned(),
    });
    assert_eq!(message.code, "internal");
    assert_eq!(
        message.message,
        format!(
            "internal error: the reader go gave a defect. Report it at https://github.com/{NAME}-dev/{NAME}/issues with the output of \"{NAME} --version\"."
        )
    );
}

#[test]
fn at_most_20_detail_lines() {
    let text: Vec<String> = (1..=23).map(|n| format!("line {n}")).collect();
    let message = broken("go.mod", None, &text.join("\n"));
    let lines: Vec<String> = message
        .standard_error()
        .lines()
        .map(str::to_owned)
        .collect();
    assert_eq!(lines.len(), 22);
    assert_eq!(lines[20], "  line 20");
    assert_eq!(lines[21], "  … 3 more lines");
}
