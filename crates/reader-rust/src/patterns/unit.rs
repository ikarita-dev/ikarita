//! The unit of a Rust pattern (03c, 04d): one crate. Its files give their
//! syntax trees one at a time: a tree that the reader kept from the walk
//! of the modules, or else a tree parsed again from the file. The sweep
//! of the patterns (`visit`) goes over the files one time and drops each
//! tree after its visit, so the memory of the patterns depends on the
//! kept trees and the largest file, not on the sum of the files (04b,
//! "The memory of the reader").

use std::cell::Cell;
use std::path::PathBuf;

use super::strip::without_tests;
use crate::source::{forget_spans, parse_full};

/// The unit of a Rust pattern: one crate (03c).
pub(crate) struct RustUnit {
    /// The package name, the default name of a clap root (04d).
    pub package: String,
    /// The files of the targets that count that parse, without test files,
    /// in the order of the stable names of their parts, then of their
    /// paths.
    files: Vec<UnitFile>,
    /// How many times a file of the unit was parsed again.
    parses: Cell<usize>,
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
    /// The file on the disk: it is parsed again for its visit.
    Disk(PathBuf),
    /// A text, for the tests.
    #[cfg(test)]
    Text(String),
    /// A file that the sweep visited: its tree is gone.
    Visited,
}

/// One file of a unit with its syntax tree, without its test items.
pub(crate) struct RustFile<'a> {
    /// The index of the file in the unit.
    pub at: usize,
    pub path: &'a str,
    pub syntax: &'a syn::File,
}

impl RustUnit {
    pub(crate) fn new(package: String, files: Vec<UnitFile>) -> Self {
        RustUnit {
            package,
            files,
            parses: Cell::new(0),
        }
    }

    /// Each file with its syntax tree, one at a time, in the order of the
    /// unit; the unit keeps its trees, for the tests of one pattern.
    #[cfg(test)]
    pub(crate) fn each(&self, mut each: impl FnMut(&RustFile<'_>)) {
        for (at, file) in self.files.iter().enumerate() {
            let parsed;
            let syntax = match &file.origin {
                Origin::Kept(syntax) => syntax,
                other => match self.parse(other) {
                    Some(syntax) => {
                        parsed = syntax;
                        &parsed
                    }
                    None => continue,
                },
            };
            let path = file.path.as_str();
            each(&RustFile { at, path, syntax });
        }
    }

    /// The sweep of the patterns: each file with its syntax tree, one at a
    /// time, in the order of the unit. Each tree is dropped after its
    /// visit, a kept tree too, so a file is visited one time only.
    /// When no kept tree is left, the texts of the parsed files are
    /// forgotten after each visit (see `forget_spans`).
    pub(crate) fn visit(&mut self, mut each: impl FnMut(&RustFile<'_>)) {
        let is_kept = |file: &UnitFile| matches!(file.origin, Origin::Kept(_));
        let mut kept = self.files.iter().filter(|file| is_kept(file)).count();
        for at in 0..self.files.len() {
            let Some(file) = self.files.get_mut(at) else {
                continue;
            };
            let origin = std::mem::replace(&mut file.origin, Origin::Visited);
            let syntax = match origin {
                Origin::Kept(syntax) => {
                    kept -= 1;
                    Some(syntax)
                }
                other => self.parse(&other),
            };
            if let Some(syntax) = syntax {
                let path = self.path(at);
                each(&RustFile {
                    at,
                    path,
                    syntax: &syntax,
                });
            }
            if kept == 0 {
                forget_spans();
            }
        }
    }

    /// The path of the file at the index.
    pub(crate) fn path(&self, at: usize) -> &str {
        self.files.get(at).map_or("", |file| file.path.as_str())
    }

    /// How many times a file of the unit was parsed again, for the tests.
    #[cfg(test)]
    pub(crate) fn parses(&self) -> usize {
        self.parses.get()
    }

    /// The tree of a file that the unit did not keep, parsed again.
    fn parse(&self, origin: &Origin) -> Option<syn::File> {
        let bytes = match origin {
            Origin::Disk(full) => std::fs::read(full).ok()?,
            #[cfg(test)]
            Origin::Text(text) => text.clone().into_bytes(),
            Origin::Kept(_) | Origin::Visited => return None,
        };
        self.parses.set(self.parses.get() + 1);
        let (_, mut syntax) = parse_full(&bytes);
        if let Some(syntax) = &mut syntax {
            without_tests(syntax);
        }
        syntax
    }
}
