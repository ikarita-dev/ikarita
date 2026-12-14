//! The Rust files of a tree as the module walk needs them (04b): the
//! `mod` items of each file, from `syn`, or from the token scan of a file
//! with a syntax error. Each file is read and parsed one time.

use std::collections::HashMap;
use std::path::PathBuf;
use std::rc::Rc;
use std::str::FromStr;

use proc_macro2::{TokenStream, TokenTree};

use syn::{Attribute, Item, ItemMod, Visibility};

use crate::attrs::{DocValue, doc_values, is_cfg_test, is_test_item, line, path_value};
use crate::code::{ScopeCode, scope_code};
use crate::patterns::{Origin, without_tests};
use crate::{guard, scan};

/// One Rust file.
#[derive(Debug, Default)]
pub(crate) struct SourceFile {
    /// True when the file gives no fact from its content: `syn` cannot
    /// parse it, it is not UTF-8, or a limit refused it (04b).
    pub syntax_error: bool,
    /// True when a limit refused the file: its size, its tokens or its
    /// depth (04b, "A file that the reader does not parse").
    pub refused: bool,
    /// The inner doc attributes at the top of the file; empty for a file
    /// with a syntax error, so that it gives no description.
    pub inner_docs: Vec<DocValue>,
    /// The `mod` items of the file, in source order.
    pub items: Vec<ModItem>,
    /// The code of the file without its inline modules (04c); empty for
    /// a file with a syntax error, so that it gives no relation.
    pub code: Rc<ScopeCode>,
    /// The tokens of a file that `syn` parsed; 0 for each other file.
    pub tokens: usize,
}

/// One `mod` item.
#[derive(Debug)]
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
#[derive(Clone, Debug, Default, PartialEq, Eq)]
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
#[derive(Debug)]
pub(crate) struct Body {
    pub items: Vec<ModItem>,
    /// The line of the closing brace.
    pub last_line: u32,
    /// The code of the body without the inline modules in it (04c).
    pub code: Rc<ScopeCode>,
}

/// The most tokens of the syntax trees that the reader keeps for the
/// patterns of one crate (04b, "The memory of the reader"): half of the
/// largest file. Real crates stay inside it, so their files are parsed
/// one time; a file past it is parsed one more time, in the sweep of the
/// patterns.
pub(crate) const KEEP: usize = guard::TOKENS / 2;

/// The files of one tree, each parsed one time for the walk. The syntax
/// trees of the patterns (04d) are kept only while the reader reads a
/// crate that uses a pattern library, at most `KEEP` tokens of them, and
/// dropped after its patterns ran.
pub(crate) struct Sources {
    root: PathBuf,
    files: HashMap<String, Rc<SourceFile>>,
    /// True while the syntax trees of the parsed files are kept.
    keep: bool,
    /// The kept syntax trees, without their test items.
    syntaxes: HashMap<String, syn::File>,
    /// The tokens of the kept syntax trees.
    kept_tokens: usize,
}

impl Sources {
    pub(crate) fn new(root: PathBuf) -> Self {
        Sources {
            root,
            files: HashMap::new(),
            keep: false,
            syntaxes: HashMap::new(),
            kept_tokens: 0,
        }
    }

    /// Keeps the syntax trees of the files parsed from now on, or not; and
    /// drops each kept tree.
    pub(crate) fn keep_syntax(&mut self, keep: bool) {
        self.keep = keep;
        self.syntaxes = HashMap::new();
        self.kept_tokens = 0;
        forget_spans();
    }

    /// How many syntax trees are kept, for the tests.
    #[cfg(test)]
    pub(crate) fn kept(&self) -> usize {
        self.syntaxes.len()
    }

    /// Where the patterns get the syntax tree of a file, without its test
    /// items: the kept tree, or else the file, which is parsed again at
    /// each visit. `None` for a file with a syntax error.
    pub(crate) fn take_syntax(&mut self, path: &str) -> Option<Origin> {
        if let Some(syntax) = self.syntaxes.remove(path) {
            return Some(Origin::Kept(syntax));
        }
        if self.get(path).syntax_error {
            return None;
        }
        Some(Origin::Disk(self.root.join(path)))
    }

    /// Sources made from texts, for the tests: each other file is empty.
    #[cfg(test)]
    pub(crate) fn from_texts(texts: &[(&str, &str)]) -> Self {
        let files = texts
            .iter()
            .map(|(path, text)| ((*path).to_owned(), Rc::new(parse(text.as_bytes()))))
            .collect();
        Sources {
            root: PathBuf::from("/nonexistent"),
            files,
            keep: false,
            syntaxes: HashMap::new(),
            kept_tokens: 0,
        }
    }

    /// The parsed file at the path relative to the root. A file that
    /// cannot be read gives no module, as a file that is not UTF-8.
    pub(crate) fn get(&mut self, path: &str) -> Rc<SourceFile> {
        if let Some(file) = self.files.get(path) {
            return Rc::clone(file);
        }
        let full = self.root.join(path);
        let too_large = std::fs::metadata(&full).is_ok_and(|data| data.len() > LIMIT as u64);
        let parsed = if too_large {
            refused()
        } else {
            parse_full(&std::fs::read(&full).unwrap_or_default())
        };
        self.insert(path, parsed)
    }

    /// Parses a text as the file at the path, as `get` does, for the tests.
    #[cfg(test)]
    pub(crate) fn insert_text(&mut self, path: &str, text: &str) -> Rc<SourceFile> {
        self.insert(path, parse_full(text.as_bytes()))
    }

    /// Adds a parsed file, and keeps its syntax tree when the reader asks
    /// for it and the kept trees stay within `KEEP` tokens.
    fn insert(&mut self, path: &str, parsed: (SourceFile, Option<syn::File>)) -> Rc<SourceFile> {
        let (file, syntax) = parsed;
        let fits = self.kept_tokens.saturating_add(file.tokens) <= KEEP;
        if let (true, true, Some(mut syntax)) = (self.keep, fits, syntax) {
            without_tests(&mut syntax);
            self.syntaxes.insert(path.to_owned(), syntax);
            self.kept_tokens += file.tokens;
        }
        let file = Rc::new(file);
        self.files.insert(path.to_owned(), Rc::clone(&file));
        if self.syntaxes.is_empty() {
            forget_spans();
        }
        file
    }
}

/// Forgets the texts of the parsed files of this thread. With the feature
/// `span-locations`, `proc_macro2` keeps the text and the line offsets of
/// each file that it parses until the end of the thread, so they would
/// add up over the files of a tree (04b, "The memory of the reader").
/// The reader calls it only when no syntax tree is alive: the facts of a
/// file hold their lines as numbers, not as spans.
pub(crate) fn forget_spans() {
    proc_macro2::extra::invalidate_current_thread_spans();
}

/// The largest Rust file that the reader parses: a larger file counts as
/// a file that a limit refuses, with no token scan (04b).
pub(crate) const LIMIT: usize = 8 << 20;

/// Parses the bytes of one Rust file.
#[cfg(test)]
pub(crate) fn parse(bytes: &[u8]) -> SourceFile {
    parse_full(bytes).0
}

/// A file with a syntax error and no module.
fn broken() -> (SourceFile, Option<syn::File>) {
    let file = SourceFile {
        syntax_error: true,
        ..SourceFile::default()
    };
    (file, None)
}

/// A file that a limit refused, with no module.
fn refused() -> (SourceFile, Option<syn::File>) {
    let file = SourceFile {
        syntax_error: true,
        refused: true,
        ..SourceFile::default()
    };
    (file, None)
}

/// Parses the bytes of one Rust file, and gives its syntax tree too.
pub(crate) fn parse_full(bytes: &[u8]) -> (SourceFile, Option<syn::File>) {
    if bytes.len() > LIMIT {
        return refused();
    }
    let Ok(text) = std::str::from_utf8(bytes) else {
        return broken();
    };
    // A file that is not a token stream, or that passes a limit of the
    // guard, does not go to `syn` (04b).
    let Ok(tokens) = TokenStream::from_str(text) else {
        return broken();
    };
    // The guard reads the tokens one time. The top-level tokens that it
    // read (at most `guard::TOKENS`) are kept for the token scan, with the
    // tokens after them: no copy of the whole token list.
    let mut rest = tokens.into_iter();
    let mut read: Vec<TokenTree> = Vec::new();
    let checked = guard::check(rest.by_ref().inspect(|token| read.push(token.clone())));
    if checked.passed {
        let made = SourceFile {
            syntax_error: true,
            refused: true,
            items: scan::mod_items_of(read.into_iter().chain(rest)),
            ..SourceFile::default()
        };
        return (made, None);
    }
    // `syn` makes its own tokens: these are not kept during the parse.
    drop((read, rest));
    match syn::parse_file(text).ok() {
        Some(file) => {
            let made = SourceFile {
                syntax_error: false,
                inner_docs: doc_values(&file.attrs, true),
                items: items_of(&file.items),
                code: Rc::new(scope_code(&file.items, true)),
                tokens: checked.tokens,
                refused: false,
            };
            (made, Some(file))
        }
        None => {
            let made = SourceFile {
                syntax_error: true,
                items: scan::mod_items(text).unwrap_or_default(),
                ..SourceFile::default()
            };
            (made, None)
        }
    }
}

/// The `mod` items of a list of items. The items inside a function, an
/// `impl`, a trait or a macro call are not visited (04b).
fn items_of(items: &[Item]) -> Vec<ModItem> {
    items
        .iter()
        .filter_map(|item| match item {
            Item::Mod(item) => Some(mod_item(item)),
            _ => None,
        })
        .collect()
}

fn mod_item(item: &ItemMod) -> ModItem {
    let mod_line = line(item.mod_token.span.start().line);
    let item_line = match &item.vis {
        Visibility::Public(token) => line(token.span.start().line),
        Visibility::Restricted(restricted) => line(restricted.pub_token.span.start().line),
        Visibility::Inherited => mod_line,
    };
    let first_line = item
        .attrs
        .iter()
        .find(|attr| matches!(attr.style, syn::AttrStyle::Outer))
        .map_or(item_line, |attr| line(attr.pound_token.span.start().line));
    let body = item.content.as_ref().map(|(brace, items)| {
        Rc::new(Body {
            items: items_of(items),
            last_line: line(brace.span.close().end().line),
            code: Rc::new(scope_code(items, false)),
        })
    });
    ModItem {
        attrs: ItemAttrs::of(&item.attrs),
        outer_docs: doc_values(&item.attrs, false),
        inner_docs: doc_values(&item.attrs, true),
        name: unraw(&item.ident.to_string()),
        mod_line,
        first_line,
        body,
    }
}

/// The name without a leading `r#`.
pub(crate) fn unraw(name: &str) -> String {
    name.strip_prefix("r#").unwrap_or(name).to_owned()
}

#[cfg(test)]
mod tests;
