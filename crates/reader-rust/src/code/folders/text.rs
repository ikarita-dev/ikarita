//! The text of a path while the reader follows it (28a, D713): its start, its fixed part, and whether a build writes it.

use ikarita_model::whole_folder;

/// The folder where a path starts (28a, D713).
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) enum Start {
    /// The folder of the source file: `include_str!`, `include_bytes!`.
    File,
    /// The folder of the crate.
    Crate,
    /// The folder where the program starts, which the code does not say.
    Run,
}

/// What an expression gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Value {
    /// A fixed path, or its fixed start when `open`.
    Path {
        start: Start,
        text: String,
        open: bool,
    },
    /// A path to what a build writes (`OUT_DIR`): no folder of the
    /// repository.
    Built,
}

/// The text of a path while it is read.
#[derive(Clone)]
pub(super) struct Text {
    pub(super) start: Start,
    pub(super) text: String,
    pub(super) open: bool,
    pub(super) built: bool,
}

impl Text {
    pub(super) fn new(start: Start, text: &str) -> Self {
        Text {
            start,
            text: text.to_owned(),
            open: false,
            built: false,
        }
    }

    /// Adds a text, or the fact that something not fixed follows.
    pub(super) fn push(&mut self, next: Option<Text>) {
        if self.open {
            return;
        }
        match next {
            Some(next) => {
                self.text.push_str(&next.text);
                self.open = next.open;
                self.built |= next.built;
            }
            None => self.open = true,
        }
    }

    pub(super) fn value(self) -> Value {
        if self.built {
            return Value::Built;
        }
        let mut text = self.text;
        if self.start != Start::Run {
            text = text.trim_start_matches('/').to_owned();
        }
        if self.open {
            text = whole_folder(&text).to_owned();
        }
        Value::Path {
            start: self.start,
            text,
            open: self.open,
        }
    }
}
