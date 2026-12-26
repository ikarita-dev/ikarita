//! The text of an error of the core.

use ikarita_model::{Folder, Place, ReaderError, ReaderId, StableName};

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
        text(ReaderError::CommandFailed {
            command: "go list".to_owned(),
            folder: Folder::root(),
            message: "late".to_owned(),
        }),
        "the reader rust: \"go list\" failed in .: late"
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
