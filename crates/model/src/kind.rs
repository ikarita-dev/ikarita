//! The kind of a part (02a, D32, D204): an open list. A reader declares
//! its kinds, each with its role, its form and the word of its language;
//! the core and the views read the role, the form and the word, never the
//! kind.

use std::borrow::Cow;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::values::{Form, Role, StoreKind};

/// The machine value of a kind, for example `crate`. It is the first piece
/// of the stable name of its parts (02d).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Kind(Cow<'static, str>);

/// One kind, as its reader declares it (03a).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PartKind {
    /// The machine value: lowercase letters, digits and `-`.
    pub value: &'static str,
    pub role: Role,
    pub form: Form,
    /// The word of the language, as the box shows it (D32). A reader can
    /// give one part a more exact word.
    pub word: &'static str,
}

impl PartKind {
    /// A kind with the plain form of its role.
    #[must_use]
    pub const fn new(value: &'static str, role: Role, word: &'static str) -> Self {
        PartKind {
            value,
            role,
            form: Form::Plain,
            word,
        }
    }

    /// The same kind with the form `cut`.
    #[must_use]
    pub const fn cut(self) -> Self {
        PartKind {
            form: Form::Cut,
            ..self
        }
    }
}

impl Kind {
    /// The machine value.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// True when the text has the form of a machine value: a lowercase
    /// letter, then lowercase letters, digits and `-` (02a).
    #[must_use]
    pub fn is_valid(&self) -> bool {
        self.0.starts_with(|c: char| c.is_ascii_lowercase())
            && self
                .0
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
    }
}

impl From<&PartKind> for Kind {
    fn from(kind: &PartKind) -> Self {
        Kind(Cow::Borrowed(kind.value))
    }
}

impl From<StoreKind> for Kind {
    fn from(kind: StoreKind) -> Self {
        Kind(Cow::Borrowed(kind.as_str()))
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

#[cfg(test)]
mod tests;
