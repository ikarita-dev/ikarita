//! The unit of a Rust pattern (03c, 04d): one crate. Each file of the unit
//! gives what each pattern takes from it: the summaries that the reader
//! took while it held the syntax tree of the file for the walk, or else
//! summaries from a tree parsed one more time and dropped at once. So the
//! patterns keep no syntax tree (04b, "The memory of the reader").

use std::cell::Cell;
use std::path::PathBuf;

use super::strip::without_tests;
use super::{RustPattern, Summary};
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

/// One file of a unit, and where its summaries come from.
pub(crate) struct UnitFile {
    pub path: String,
    pub origin: Origin,
}

/// Where the summaries of a file come from.
pub(crate) enum Origin {
    /// The summaries that the reader took during the walk, one for each
    /// pattern of the crate, in the order of the patterns.
    Summed(Vec<Summary>),
    /// The file on the disk: it is parsed one more time.
    Disk(PathBuf),
    /// A text, for the tests.
    #[cfg(test)]
    Text(String),
}

/// One file of a unit with its syntax tree, without its test items, for
/// the tests.
#[cfg(test)]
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

    /// The summaries of the files for the patterns: one list for each
    /// pattern of `used`, each in the order of the unit. A file that does
    /// not parse again (it changed on the disk) gives empty summaries.
    pub(crate) fn summaries(&mut self, used: &[&dyn RustPattern]) -> Vec<Vec<Summary>> {
        let mut lists: Vec<Vec<Summary>> = used.iter().map(|_| Vec::new()).collect();
        for at in 0..self.files.len() {
            let Some(file) = self.files.get_mut(at) else {
                continue;
            };
            let origin = std::mem::replace(&mut file.origin, Origin::Summed(Vec::new()));
            let summaries = match origin {
                Origin::Summed(summaries) => summaries,
                other => self.parse(&other).map_or_else(Vec::new, |syntax| {
                    let path = self.path(at);
                    let summaries = used
                        .iter()
                        .map(|pattern| pattern.summary(path, &syntax))
                        .collect();
                    drop(syntax);
                    forget_spans();
                    summaries
                }),
            };
            let mut summaries = summaries.into_iter();
            for list in &mut lists {
                list.push(summaries.next().unwrap_or(Summary::Steps(Vec::new())));
            }
        }
        lists
    }

    /// Each file with its syntax tree, one at a time, in the order of the
    /// unit, for the tests of one pattern.
    #[cfg(test)]
    pub(crate) fn each(&self, mut each: impl FnMut(&RustFile<'_>)) {
        for (at, file) in self.files.iter().enumerate() {
            if let Some(syntax) = self.parse(&file.origin) {
                let path = file.path.as_str();
                each(&RustFile {
                    at,
                    path,
                    syntax: &syntax,
                });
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

    /// The tree of a file that has no summaries, parsed again.
    fn parse(&self, origin: &Origin) -> Option<syn::File> {
        let bytes = match origin {
            Origin::Disk(full) => std::fs::read(full).ok()?,
            #[cfg(test)]
            Origin::Text(text) => text.clone().into_bytes(),
            Origin::Summed(_) => return None,
        };
        self.parses.set(self.parses.get() + 1);
        let (_, mut syntax) = parse_full(&bytes);
        if let Some(syntax) = &mut syntax {
            without_tests(syntax);
        }
        syntax
    }
}
