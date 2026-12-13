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
use crate::patterns::without_tests;
use crate::{guard, scan};

/// One Rust file.
#[derive(Debug, Default)]
pub(crate) struct SourceFile {
    /// True when `syn` cannot parse the file, or it is not UTF-8 (04b).
    pub syntax_error: bool,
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
    /// The items of a module written inside a file (`mod x { … }`).
    pub body: Option<Body>,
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

/// The files of one tree, each parsed one time. The syntax trees of the
/// patterns (04d) are kept only while the reader reads a crate that uses
/// a pattern library, and dropped after its patterns ran.
pub(crate) struct Sources {
    root: PathBuf,
    files: HashMap<String, Rc<SourceFile>>,
    /// True while the syntax trees of the parsed files are kept.
    keep: bool,
    /// The kept syntax trees, without their test items.
    syntaxes: HashMap<String, syn::File>,
}

impl Sources {
    pub(crate) fn new(root: PathBuf) -> Self {
        Sources {
            root,
            files: HashMap::new(),
            keep: false,
            syntaxes: HashMap::new(),
        }
    }

    /// Keeps the syntax trees of the files parsed from now on, or not; and
    /// drops each kept tree.
    pub(crate) fn keep_syntax(&mut self, keep: bool) {
        self.keep = keep;
        self.syntaxes = HashMap::new();
    }

    /// How many syntax trees are kept, for the tests.
    #[cfg(test)]
    pub(crate) fn kept(&self) -> usize {
        self.syntaxes.len()
    }

    /// The syntax tree of a file without its test items, for the patterns.
    /// A file parsed while no tree was kept is parsed again. `None` for a
    /// file with a syntax error.
    pub(crate) fn take_syntax(&mut self, path: &str) -> Option<syn::File> {
        if let Some(syntax) = self.syntaxes.remove(path) {
            return Some(syntax);
        }
        if self.get(path).syntax_error {
            return None;
        }
        let (_, mut syntax) = parse_full(&std::fs::read(self.root.join(path)).ok()?);
        if let Some(syntax) = &mut syntax {
            without_tests(syntax);
        }
        syntax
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
        let file = if too_large {
            SourceFile {
                syntax_error: true,
                ..SourceFile::default()
            }
        } else {
            let (file, syntax) = parse_full(&std::fs::read(&full).unwrap_or_default());
            if let (true, Some(mut syntax)) = (self.keep, syntax) {
                without_tests(&mut syntax);
                self.syntaxes.insert(path.to_owned(), syntax);
            }
            file
        };
        let file = Rc::new(file);
        self.files.insert(path.to_owned(), Rc::clone(&file));
        file
    }
}

/// The largest Rust file that the reader parses: a larger file counts as
/// a file with a syntax error, with no token scan (04b).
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

/// Parses the bytes of one Rust file, and gives its syntax tree too.
pub(crate) fn parse_full(bytes: &[u8]) -> (SourceFile, Option<syn::File>) {
    if bytes.len() > LIMIT {
        return broken();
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
    let deep = guard::too_deep_tokens(rest.by_ref().inspect(|token| read.push(token.clone())));
    if deep {
        let made = SourceFile {
            syntax_error: true,
            inner_docs: Vec::new(),
            items: scan::mod_items_of(read.into_iter().chain(rest)),
            code: Rc::default(),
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
            };
            (made, Some(file))
        }
        None => {
            let made = SourceFile {
                syntax_error: true,
                inner_docs: Vec::new(),
                items: scan::mod_items(text).unwrap_or_default(),
                code: Rc::default(),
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
    let body = item.content.as_ref().map(|(brace, items)| Body {
        items: items_of(items),
        last_line: line(brace.span.close().end().line),
        code: Rc::new(scope_code(items, false)),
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
