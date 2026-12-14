//! The files of the unit of a Go pattern (05a, "The memory of the
//! reader"): each file gives its syntax tree one at a time, the tree that
//! the reader kept, or else a tree parsed again from the file and dropped
//! after its visit. So the memory of the patterns depends on the largest
//! file, not on the sum of the files of a package.

use std::ops::Deref;
use std::path::PathBuf;

use crate::parse::{GoParser, Syntax};

/// The most tokens of the syntax trees that the reader keeps for the
/// patterns of one Go package: an eighth of the largest file.
pub(crate) const KEEP: usize = crate::tokens::TOKENS / 8;

/// One file of a unit that parses.
pub(crate) struct GoSource {
    pub path: String,
    /// The import paths of the file.
    pub imports: Vec<String>,
    origin: Origin,
}

/// Where the syntax tree of a file comes from.
enum Origin {
    /// The tree that the reader kept.
    Kept(Syntax),
    /// The file on the disk: it is read and parsed again at each visit.
    Disk(PathBuf),
    /// A text, for the tests.
    #[cfg(test)]
    Text(String),
}

/// A syntax tree that the unit kept, or one parsed for this visit.
pub(crate) enum SyntaxRef<'a> {
    Kept(&'a Syntax),
    Parsed(Syntax),
}

impl Deref for SyntaxRef<'_> {
    type Target = Syntax;

    fn deref(&self) -> &Syntax {
        match self {
            SyntaxRef::Kept(syntax) => syntax,
            SyntaxRef::Parsed(syntax) => syntax,
        }
    }
}

impl GoSource {
    /// A file whose tree the reader keeps.
    pub(crate) fn kept(path: String, imports: Vec<String>, syntax: Syntax) -> Self {
        GoSource {
            path,
            imports,
            origin: Origin::Kept(syntax),
        }
    }

    /// A file that is parsed again from its full path at each visit.
    pub(crate) fn on_disk(path: String, imports: Vec<String>, full: PathBuf) -> Self {
        GoSource {
            path,
            imports,
            origin: Origin::Disk(full),
        }
    }

    /// A file that is parsed again from its text at each visit.
    #[cfg(test)]
    pub(crate) fn text(path: String, imports: Vec<String>, text: String) -> Self {
        GoSource {
            path,
            imports,
            origin: Origin::Text(text),
        }
    }

    /// True when the reader kept the tree of the file, for the tests.
    #[cfg(test)]
    pub(crate) fn is_kept(&self) -> bool {
        matches!(self.origin, Origin::Kept(_))
    }

    /// The syntax tree of the file; `None` when it does not parse again
    /// (it changed on the disk), or passes a limit now.
    pub(crate) fn syntax(&self) -> Option<SyntaxRef<'_>> {
        let bytes = match &self.origin {
            Origin::Kept(syntax) => return Some(SyntaxRef::Kept(syntax)),
            Origin::Disk(full) => std::fs::read(full).ok()?,
            #[cfg(test)]
            Origin::Text(text) => text.clone().into_bytes(),
        };
        let small = bytes.len() as u64 <= crate::package::LIMIT
            && crate::tokens::count(&bytes) <= crate::tokens::TOKENS;
        if !small {
            return None;
        }
        let (_, syntax) = GoParser::new().ok()?.parse_with_tree(&bytes)?;
        Some(SyntaxRef::Parsed(syntax))
    }
}
