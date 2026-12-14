//! The unit of a Rust pattern (03c, 04d): one crate. Its files give their
//! syntax trees one at a time: a tree that the reader kept from the walk
//! of the modules, or else a tree parsed again from the file and dropped
//! after its visit. So the memory of the patterns depends on the largest
//! file, not on the sum of the files (04b, "The memory of the reader").

use std::ops::Deref;
use std::path::PathBuf;

use super::strip::without_tests;
use crate::source::parse_full;

/// The unit of a Rust pattern: one crate (03c).
pub(crate) struct RustUnit {
    /// The package name, the default name of a clap root (04d).
    pub package: String,
    /// The files of the targets that count that parse, without test files,
    /// in the order of the stable names of their parts, then of their
    /// paths.
    files: Vec<UnitFile>,
}

/// One file of a unit, and where its syntax tree comes from.
pub(crate) struct UnitFile {
    pub path: String,
    pub origin: Origin,
}

/// Where the syntax tree of a file comes from.
pub(crate) enum Origin {
    /// The tree that the reader kept, without its test items.
    Kept(syn::File),
    /// The file on the disk: it is parsed again for each visit.
    Disk(PathBuf),
    /// A text, for the tests.
    #[cfg(test)]
    Text(String),
}

/// One file of a unit with its syntax tree, without its test items.
pub(crate) struct RustFile<'a> {
    /// The index of the file in the unit.
    pub at: usize,
    pub path: &'a str,
    pub syntax: Syntax<'a>,
}

/// A syntax tree that the unit kept, or one parsed for this visit.
pub(crate) enum Syntax<'a> {
    Kept(&'a syn::File),
    Parsed(syn::File),
}

impl Deref for Syntax<'_> {
    type Target = syn::File;

    fn deref(&self) -> &syn::File {
        match self {
            Syntax::Kept(syntax) => syntax,
            Syntax::Parsed(syntax) => syntax,
        }
    }
}

impl RustUnit {
    pub(crate) fn new(package: String, files: Vec<UnitFile>) -> Self {
        RustUnit { package, files }
    }

    /// The files with their syntax trees, one at a time. A file that does
    /// not parse again (it changed on the disk) is left out.
    pub(crate) fn files(&self) -> impl Iterator<Item = RustFile<'_>> {
        self.files.iter().enumerate().filter_map(|(at, file)| {
            Some(RustFile {
                at,
                path: &file.path,
                syntax: file.origin.syntax()?,
            })
        })
    }

    /// The path of the file at the index.
    pub(crate) fn path(&self, at: usize) -> &str {
        self.files.get(at).map_or("", |file| file.path.as_str())
    }
}

impl Origin {
    fn syntax(&self) -> Option<Syntax<'_>> {
        let bytes = match self {
            Origin::Kept(syntax) => return Some(Syntax::Kept(syntax)),
            Origin::Disk(full) => std::fs::read(full).ok()?,
            #[cfg(test)]
            Origin::Text(text) => text.clone().into_bytes(),
        };
        let (_, mut syntax) = parse_full(&bytes);
        if let Some(syntax) = &mut syntax {
            without_tests(syntax);
        }
        syntax.map(Syntax::Parsed)
    }
}
