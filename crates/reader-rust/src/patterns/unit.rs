//! The unit of a Rust pattern (03c, 04d): one crate. Each file of the unit
//! gives what each pattern takes from it: the summaries that the reader
//! took while it held the syntax tree of the file for the walk, or else
//! summaries from a tree parsed one more time (in the parse child) and
//! dropped at once. So the patterns keep no syntax tree (04b, "The memory
//! of the reader").

#[cfg(test)]
use std::cell::Cell;

#[cfg(test)]
use super::strip::without_tests;
use super::{RustPattern, Summary};
#[cfg(test)]
use crate::source::{forget_spans, parse_full};

/// The unit of a Rust pattern: one crate (03c).
pub(crate) struct RustUnit {
    /// The package name, the default name of a clap root (04d).
    pub package: String,
    /// The files of the targets that count that parse, without test files,
    /// in the order of the stable names of their parts, then of their
    /// paths.
    files: Vec<UnitFile>,
    /// How many times a file of the unit was parsed again, for the tests.
    #[cfg(test)]
    parses: Cell<usize>,
}

/// One file of a unit, and where its summaries come from.
pub(crate) struct UnitFile {
    pub path: String,
    pub origin: Origin,
}

/// Where the summaries of a file come from.
pub(crate) enum Origin {
    /// The summaries that the reader took during the walk, or from the
    /// file parsed one more time, one for each pattern of the crate, in
    /// the order of the patterns; empty when the file does not parse
    /// again.
    Summed(Vec<Summary>),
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
            #[cfg(test)]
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
            let summaries = self.summaries_of(origin, at, used);
            let mut summaries = summaries.into_iter();
            for list in &mut lists {
                list.push(summaries.next().unwrap_or(Summary::Steps(Vec::new())));
            }
        }
        lists
    }

    /// The summaries of one file of the unit.
    #[cfg(not(test))]
    fn summaries_of(&self, origin: Origin, _: usize, _: &[&dyn RustPattern]) -> Vec<Summary> {
        let Origin::Summed(summaries) = origin;
        summaries
    }

    /// The summaries of one file of the unit; a text of a test is parsed
    /// again, one time for all the patterns.
    #[cfg(test)]
    fn summaries_of(&self, origin: Origin, at: usize, used: &[&dyn RustPattern]) -> Vec<Summary> {
        if let Origin::Summed(summaries) = origin {
            return summaries;
        }
        self.parse(&origin).map_or_else(Vec::new, |syntax| {
            let path = self.path(at);
            let summaries = used
                .iter()
                .map(|pattern| pattern.summary(path, &syntax))
                .collect();
            drop(syntax);
            forget_spans();
            summaries
        })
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

    /// The tree of a file of a test that has no summaries, parsed again.
    #[cfg(test)]
    fn parse(&self, origin: &Origin) -> Option<syn::File> {
        let bytes = match origin {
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
