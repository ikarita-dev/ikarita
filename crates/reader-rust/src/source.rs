//! The Rust files of a tree as the module walk needs them (04b): the
//! `mod` items of each file, from `syn`, or from the token scan of a file
//! with a syntax error. Each file is read and parsed one time.

use std::collections::{BTreeMap, HashMap};
#[cfg(test)]
use std::path::PathBuf;
use std::rc::Rc;

use syn::Attribute;

use crate::attrs::{DocValue, is_cfg_test, is_test_item, path_value};
use crate::child::{Parsed, Parser, request_of};
use crate::code::ScopeCode;
use crate::patterns::{Origin, RustPattern, Summary};
use crate::request::Outline;

mod parse;

#[cfg(test)]
pub(crate) use parse::parse_full;
pub(crate) use parse::{LIMIT, parse_counted, refused};

/// One Rust file.
#[derive(Debug, Default, serde::Serialize, serde::Deserialize)]
pub(crate) struct SourceFile {
    /// True when the file gives no fact from its content: `syn` cannot
    /// parse it, it is not UTF-8, or a limit refused it (04b).
    pub syntax_error: bool,
    /// True when a limit refused the file: its size, its tokens or its
    /// depth (04b, "A file that the reader does not parse"), or its parse
    /// child stopped (03e).
    pub refused: bool,
    /// True when the file has more code facts than the budget of paths:
    /// the reader kept only the first ones (04c).
    pub over_paths: bool,
    /// The inner doc attributes at the top of the file; empty for a file
    /// with a syntax error, so that it gives no description.
    pub inner_docs: Vec<DocValue>,
    /// The `mod` items of the file, in source order.
    pub items: Vec<ModItem>,
    /// The code of the file without its inline modules (04c); empty for
    /// a file with a syntax error, so that it gives no relation.
    pub code: Rc<ScopeCode>,
}

/// One `mod` item.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct ModItem {
    /// What its outer attributes say.
    pub attrs: ItemAttrs,
    /// The outer doc attributes; empty for an item of the token scan.
    pub outer_docs: Vec<DocValue>,
    /// The inner doc attributes inside the braces of an inline module.
    pub inner_docs: Vec<DocValue>,
    /// The name, without a `r#` prefix.
    pub name: String,
    /// The line of the word `mod`.
    pub mod_line: u32,
    /// The first line of its attributes and doc comments, or of the item.
    pub first_line: u32,
    /// The items of a module written inside a file (`mod x { … }`),
    /// shared with the frame of the walk that walks them.
    pub body: Option<Rc<Body>>,
}

/// What the outer attributes of a `mod` item say (04a, 04b).
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub(crate) struct ItemAttrs {
    /// A `cfg` that needs `test`: a test module.
    pub test_module: bool,
    /// A test item: a test module, or an attribute that ends with `test`.
    pub test_item: bool,
    /// The value of `#[path]`.
    pub path: Option<String>,
}

impl ItemAttrs {
    pub(crate) fn of(attrs: &[Attribute]) -> Self {
        ItemAttrs {
            test_module: attrs.iter().any(is_cfg_test),
            test_item: is_test_item(attrs),
            path: path_value(attrs),
        }
    }
}

/// The inside of a module written inside a file.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(crate) struct Body {
    pub items: Vec<ModItem>,
    /// The line of the closing brace.
    pub last_line: u32,
    /// The code of the body without the inline modules in it (04c).
    pub code: Rc<ScopeCode>,
}

/// The files of one tree, each parsed one time for the walk. While the
/// reader walks a crate that uses a pattern library, it gives the syntax
/// tree of each file that it parses to the patterns of the crate (04d),
/// and keeps their small summaries, not the tree, until its patterns ran
/// (04b, "The memory of the reader").
pub(crate) struct Sources {
    /// The parse of each file: in a parse child, or in this process
    /// (03e, "The parse child").
    parser: Parser,
    files: HashMap<String, Rc<SourceFile>>,
    /// The patterns of the crate that the reader walks.
    used: Vec<&'static dyn RustPattern>,
    /// The summaries of the files of the crate, one for each pattern.
    summaries: HashMap<String, Vec<Summary>>,
    /// True while the reader walks a crate whose functions it follows.
    follow: bool,
    /// The outlines of the files of the followed crates (33d).
    outlines: HashMap<String, Outline>,
    /// While the reader finds the files of the walk ahead: the request and
    /// the path of each file that is not parsed yet.
    missing: Option<Vec<(Vec<u8>, String)>>,
}

impl Sources {
    /// The sources of the tree at the root, parsed in this process.
    #[cfg(test)]
    pub(crate) fn new(root: PathBuf) -> Self {
        Self::with_parser(Parser::new(root, None))
    }

    pub(crate) fn with_parser(parser: Parser) -> Self {
        Sources {
            parser,
            files: HashMap::new(),
            used: Vec::new(),
            summaries: HashMap::new(),
            follow: false,
            outlines: HashMap::new(),
            missing: None,
        }
    }

    /// The first failure of the parse children: the reader then stops
    /// with an internal error.
    pub(crate) fn failure(&self) -> Option<&str> {
        self.parser.failure()
    }

    /// Takes the summaries of these patterns from the files parsed from
    /// now on, and drops the summaries taken before.
    pub(crate) fn summarize(&mut self, used: Vec<&'static dyn RustPattern>) {
        self.used = used;
        self.summaries = HashMap::new();
    }

    /// Takes the outline of each file parsed from now on, or not.
    pub(crate) fn follow(&mut self, follow: bool) {
        self.follow = follow;
    }

    /// Walks with the files that are parsed, without the ones that are not,
    /// then parses these all together (D1100).
    pub(crate) fn walk_ahead(&mut self, walk: impl FnOnce(&mut Self)) {
        self.missing = Some(Vec::new());
        walk(self);
        // Two crates can have a file of the same path.
        let missing: BTreeMap<_, _> = self.missing.take().into_iter().flatten().collect();
        self.parser.read_ahead(missing.into_iter().collect());
    }

    /// How many files `walk_ahead` did not have until now.
    pub(crate) fn missing(&self) -> usize {
        self.missing.as_ref().map_or(0, Vec::len)
    }

    /// True when the files go to a parse child.
    pub(crate) fn has_child(&self) -> bool {
        self.parser.has_child()
    }

    /// The outlines of the files of the followed crates.
    pub(crate) fn outlines(&mut self) -> HashMap<String, Outline> {
        std::mem::take(&mut self.outlines)
    }

    /// How many files have summaries, for the tests.
    #[cfg(test)]
    pub(crate) fn summed(&self) -> usize {
        self.summaries.len()
    }

    /// The summaries of a file for the patterns of the crate: the
    /// summaries of the walk, or else the summaries of the file parsed one
    /// more time, for all the patterns together. `None` for a file with a
    /// syntax error; empty summaries when the file does not parse again.
    pub(crate) fn take_summaries(&mut self, path: &str) -> Option<Origin> {
        if let Some(summaries) = self.summaries.remove(path) {
            return Some(Origin::Summed(summaries));
        }
        if self.get(path).syntax_error {
            return None;
        }
        let reply = self.parser.parse(path, &self.used, false, false);
        Some(Origin::Summed(reply.summaries.unwrap_or_default()))
    }

    /// Sources made from texts, for the tests: each other file is empty.
    #[cfg(test)]
    pub(crate) fn from_texts(texts: &[(&str, &str)]) -> Self {
        let mut sources = Sources::new(PathBuf::from("/nonexistent"));
        sources.files = texts
            .iter()
            .map(|(path, text)| ((*path).to_owned(), Rc::new(parse(text.as_bytes()))))
            .collect();
        sources
    }

    /// The parsed file at the path relative to the root, and the
    /// summaries of the patterns of the crate from its tree. A file that
    /// cannot be read gives no module, as a file that is not UTF-8.
    pub(crate) fn get(&mut self, path: &str) -> Rc<SourceFile> {
        if let Some(missing) = &mut self.missing {
            let request = request_of(path, &self.used, true, self.follow).unwrap_or_default();
            return self.parser.seen_ahead(&request).unwrap_or_else(|| {
                missing.push((request, path.to_owned()));
                Rc::new(refused())
            });
        }
        if let Some(file) = self.files.get(path) {
            let file = Rc::clone(file);
            // A crate that the reader does not follow has the file too.
            if self.follow && !file.syntax_error && !self.outlines.contains_key(path) {
                let reply = self.parser.parse(path, &[], false, true);
                self.outlines
                    .insert(path.to_owned(), reply.outline.unwrap_or_default());
            }
            return file;
        }
        let parsed = self.parser.walked(path, &self.used, self.follow);
        self.insert(path, parsed)
    }

    /// Parses a text as the file at the path, as `get` does, for the tests.
    #[cfg(test)]
    pub(crate) fn insert_text(&mut self, path: &str, text: &str) -> Rc<SourceFile> {
        let reply = crate::child::reply_of(path, text.as_bytes(), &self.used, true, self.follow).0;
        let parsed = Parsed {
            file: Rc::new(reply.file.unwrap_or_else(refused)),
            summaries: reply.summaries,
            outline: reply.outline,
        };
        self.insert(path, parsed)
    }

    /// Adds a parsed file and the summaries of its tree.
    fn insert(&mut self, path: &str, parsed: Parsed) -> Rc<SourceFile> {
        if let (false, Some(summaries)) = (self.used.is_empty(), parsed.summaries) {
            self.summaries.insert(path.to_owned(), summaries);
        }
        if let Some(outline) = parsed.outline {
            self.outlines.insert(path.to_owned(), outline);
        }
        self.files.insert(path.to_owned(), Rc::clone(&parsed.file));
        parsed.file
    }
}

/// Parses the bytes of one Rust file, for the tests.
#[cfg(test)]
pub(crate) fn parse(bytes: &[u8]) -> SourceFile {
    parse_full(bytes).0
}

/// Forgets the texts of the parsed files of this thread. With the feature
/// `span-locations`, `proc_macro2` keeps the text and the line offsets of
/// each file that it parses until the end of the thread, so they would
/// add up over the files of a tree (04b, "The memory of the reader").
/// The reader calls it when no syntax tree is alive: the facts of a file
/// and the summaries of the patterns hold their lines as numbers, not as
/// spans.
pub(crate) fn forget_spans() {
    proc_macro2::extra::invalidate_current_thread_spans();
}

/// The name without a leading `r#`.
pub(crate) fn unraw(name: impl ToString) -> String {
    let mut name = name.to_string();
    if name.starts_with("r#") {
        name.drain(..2);
    }
    name
}

#[cfg(test)]
mod tests;
