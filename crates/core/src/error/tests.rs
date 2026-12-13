//! The text of an error of the core.

use ikarita_model::{Folder, Place, Program, ReaderError, ReaderId, StableName};

use super::CoreError;

fn text(error: ReaderError) -> String {
    CoreError::Reader {
        reader: ReaderId::Rust,
        error,
    }
    .to_string()
}

#[test]
fn a_reader_error_is_plain_text() {
    assert_eq!(
        text(ReaderError::MissingCommand {
            command: Program::Cargo,
            needed_for: "Cargo.toml".to_owned(),
        }),
        "the reader rust needs the command \"cargo\" for Cargo.toml, and it was not found"
    );
    assert_eq!(
        text(ReaderError::BrokenManifest {
            path: "Cargo.toml".to_owned(),
            line: Some(3),
            message: "bad".to_owned(),
        }),
        "the reader rust cannot read Cargo.toml:3: bad"
    );
    assert_eq!(
        text(ReaderError::BrokenManifest {
            path: "go.mod".to_owned(),
            line: None,
            message: "bad".to_owned(),
        }),
        "the reader rust cannot read go.mod: bad"
    );
    assert_eq!(
        text(ReaderError::CommandFailed {
            command: "cargo metadata".to_owned(),
            folder: Folder::root(),
            message: "late".to_owned(),
        }),
        "the reader rust: \"cargo metadata\" failed in .: late"
    );
    assert_eq!(
        text(ReaderError::SameStableName {
            name: StableName::from_text("crate:a"),
            places: vec![Place::file("Cargo.toml")],
        }),
        "the reader rust gave two parts the stable name crate:a"
    );
    assert_eq!(
        text(ReaderError::Internal {
            message: "a defect".to_owned(),
        }),
        "the reader rust has a defect: a defect"
    );
}
