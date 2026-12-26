//! The parse of one code file with tree-sitter (27a, "The parser"; 27b,
//! "Descriptions"; 27c, "The references"): its `class` and `module`
//! declarations with their doc comments, its constant references with
//! their nesting, its `require` lines, and its file comment. The tree is
//! walked with a cursor, not by recursion.

use std::borrow::Cow;

use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser, Tree};

mod address;
mod autoload;
mod chain;
mod collect;
mod constant;
mod doc;
mod dsl;
mod env;
mod gemfile;
mod inside;
mod model;
mod reads;
mod redirects;
pub(crate) mod repair;
mod settings;
mod shown;
mod views;
mod walk;

pub(crate) use address::FoundAddress;
pub(crate) use chain::{Chain, Link, Root};
pub(crate) use doc::Doc;
pub(crate) use dsl::{Arg, DslFile};
pub(crate) use env::{EnvRead, LocalAddress};
pub(crate) use gemfile::{Gem, Gemfile, Gemspec};
pub(crate) use inside::{Inside, Macro, Member};
pub(crate) use model::{Association, Def};
pub(crate) use reads::{FoundRead, Start as ReadStart};
pub(crate) use settings::{Setting, SettingKind, stores, tables};
pub(crate) use shown::{ShownKind, ShownName};

/// The most references and requires of one file that count (27a).
pub(crate) const REFERENCES: usize = 10_000;

/// One `class` or `module` statement.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Decl {
    /// The full name: the names of the declarations around it joined with
    /// `::`, as Ruby writes them (27c, "The index").
    pub name: String,
    pub line: u32,
    /// True for a statement at the top of the file, in no other one.
    pub top: bool,
    /// The superclass of a `class`, when it is a constant name.
    pub superclass: Option<String>,
    /// The index in `RbFile::nestings` of the statements around it: Ruby
    /// looks for the superclass there, and not in the new class.
    pub outer: u32,
    /// The `#` block directly above the statement (27b).
    pub doc: Option<Doc>,
}

/// One constant name as the code writes it (`Order`, `Billing::Refund`,
/// `::Order`), with the index of its nesting in `RbFile::nestings`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Reference {
    pub name: String,
    pub nesting: u32,
    pub line: u32,
}

/// The form of a `require` line (27c).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum RequireKind {
    /// `require_relative "x"`: from the folder of the file.
    Relative,
    /// `require "x"` and `autoload :Name, "x"`: from the load folders.
    Require,
    /// `load "x.rb"`: from the App folder.
    Load,
}

/// One `require` with a fixed text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Require {
    pub kind: RequireKind,
    pub name: String,
    pub line: u32,
}

/// What the reader takes from one code file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct RbFile {
    pub decls: Vec<Decl>,
    /// Each distinct reference and nesting, at its first line.
    pub references: Vec<Reference>,
    /// The nestings: the full names of the statements around a
    /// reference, innermost first (27c, "The resolution").
    pub nestings: Vec<Vec<String>>,
    pub requires: Vec<Require>,
    /// The first line of a `require` whose path is not a fixed text.
    pub dynamic: Option<u32>,
    /// The first comment of the file before any code (27b, step 4).
    pub doc: Option<Doc>,
    /// The names of `config.autoload_lib(ignore: …)` (27a).
    pub autoload_ignore: Vec<String>,
    /// The other folders that a Rails app loads (33h).
    pub autoload: Vec<String>,
    /// The reads of an environment variable (27c, "Variables").
    pub env: Vec<EnvRead>,
    /// The local addresses (27c, D441).
    pub locals: Vec<LocalAddress>,
    /// The associations of a model (27e, D417).
    pub associations: Vec<Association>,
    /// The lines of each `def` name (27e, D415).
    pub defs: Vec<Def>,
    /// The templates that the code names (33f).
    pub shown: Vec<ShownName>,
    /// What each method does (33h).
    pub inside: Inside,
    /// The tables of the models, and the names in the settings of the e-mails,
    /// the files and the sign-in (33f).
    pub settings: Vec<Setting>,
    /// The addresses of the strings (22a, 27e, D419).
    pub addresses: Vec<FoundAddress>,
    /// The first line of a string whose host is not a fixed text (D302).
    pub host_dynamic: Option<u32>,
    /// The paths that its calls read (28a).
    pub reads: Vec<FoundRead>,
    /// The first line of a read whose path is not a fixed text.
    pub read_dynamic: Option<u32>,
    /// True when the tree has an error: the file is read only in part
    /// (D229).
    pub partial: bool,
    /// True when the file has more references and requires than
    /// `REFERENCES`.
    pub over: bool,
}

impl RbFile {
    /// The class of a file: the one with the name of the file, else the first
    /// one below another class. `LoginError < StandardError` can stand before
    /// the controller.
    pub(crate) fn main(&self, path: &str) -> Option<&Decl> {
        let file = path.rsplit('/').next().unwrap_or(path);
        let stem = file.strip_suffix(".rb").unwrap_or(file);
        let mut own = self.decls.iter().filter(|decl| decl.superclass.is_some());
        let named = |decl: &&Decl| {
            let last = decl.name.rsplit("::").next().unwrap_or_default();
            crate::index::underscore(last) == stem
        };
        own.clone().find(named).or_else(|| own.next())
    }
}

/// The parser of the reader; one for each run.
pub(crate) struct RbParser {
    parser: Parser,
}

impl RbParser {
    /// The parser with the grammar of Ruby.
    ///
    /// # Errors
    ///
    /// A text when the grammar does not fit the library: a defect.
    pub(crate) fn new() -> Result<Self, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_ruby::LANGUAGE.into())
            .map_err(|error| format!("the grammar of Ruby cannot be loaded: {error}"))?;
        Ok(RbParser { parser })
    }

    /// The tree, with the text that it is of.
    fn tree<'s>(&mut self, source: &'s str) -> Option<(Tree, Cow<'s, str>)> {
        let (tree, text) = repair::parse(&mut self.parser, source)?;
        Some((
            tree,
            text.map_or(Cow::Borrowed(source), |own| Cow::Owned(own.text)),
        ))
    }

    /// The facts of a code file.
    pub(crate) fn code(&mut self, source: &str) -> RbFile {
        self.tree(source).map_or_else(
            || RbFile {
                partial: true,
                ..RbFile::default()
            },
            |(tree, source)| {
                let mut file = walk::facts_of(&tree, &source);
                file.inside = inside::inside(&tree, &source);
                if address::has_address(&source) || reads::has_read(&source) {
                    let collector = collect::collect(&tree, &source);
                    address::addresses(&collector, &source, &mut file);
                    reads::reads(&collector, &source, &mut file);
                }
                file
            },
        )
    }

    /// What the Ruby code of a view does (33h).
    pub(crate) fn view(&mut self, path: &str, source: &str) -> Inside {
        let code = views::code(path, source);
        let tree = self.parser.parse(&code, None);
        tree.map_or_else(Inside::default, |tree| inside::inside(&tree, &code))
    }

    /// The gems of a `Gemfile`.
    pub(crate) fn gemfile(&mut self, source: &str) -> Gemfile {
        self.tree(source).map_or_else(
            || Gemfile {
                partial: true,
                ..Gemfile::default()
            },
            |(tree, source)| gemfile::gemfile(&tree, &source),
        )
    }

    /// The calls of a file of calls as data (27e).
    pub(crate) fn dsl(&mut self, source: &str) -> DslFile {
        self.tree(source).map_or_else(
            || DslFile {
                partial: true,
                ..DslFile::default()
            },
            |(tree, source)| dsl::dsl_of(&tree, &source),
        )
    }

    /// The fields of a `.gemspec`.
    pub(crate) fn gemspec(&mut self, source: &str) -> Gemspec {
        self.tree(source).map_or_else(
            || Gemspec {
                partial: true,
                ..Gemspec::default()
            },
            |(tree, source)| gemfile::gemspec(&tree, &source),
        )
    }
}

/// The line (from 1) of a node.
pub(crate) fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The text of a node.
pub(crate) fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    source.get(node.byte_range()).unwrap_or_default()
}

/// The value of a string with no interpolation and no escape; `None` for
/// each other node.
pub(crate) fn fixed_text(node: Node<'_>, source: &str) -> Option<String> {
    if !matches!(node.kind(), "string" | "bare_string") {
        return None;
    }
    let mut value = String::new();
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        if child.kind() != "string_content" {
            return None;
        }
        value.push_str(text(child, source));
    }
    Some(value)
}

/// The name of a symbol (`:test`) or a fixed string.
pub(crate) fn symbol_or_text(node: Node<'_>, source: &str) -> Option<String> {
    match node.kind() {
        "simple_symbol" => Some(text(node, source).trim_start_matches(':').to_owned()),
        _ => fixed_text(node, source),
    }
}

/// The texts of an array of fixed strings: `["a", "b"]` or `%w[a b]`.
pub(crate) fn texts_of(node: Node<'_>, source: &str) -> Option<Vec<String>> {
    if !matches!(node.kind(), "array" | "string_array") {
        return None;
    }
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .map(|item| symbol_or_text(item, source))
        .collect()
}

/// The first byte of the first error: a missing node, a sign that an
/// error node holds directly, or an empty error node. An error node can
/// hold whole statements before its first bad token (the recovery of
/// tree-sitter): they count (D229).
pub(crate) fn first_error(tree: &Tree) -> Option<usize> {
    if !tree.root_node().has_error() {
        return None;
    }
    let mut first_node = None;
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        if node.is_error() {
            first_node.get_or_insert(node.start_byte());
        }
        // A keyword in an error node (`class`, `def`) is the start of a
        // statement that the recovery could not finish, not the error.
        let in_error = node.parent().is_some_and(|parent| parent.is_error());
        let keyword = node.kind().bytes().all(|byte| byte.is_ascii_lowercase());
        if node.is_missing()
            || (node.is_error() && node.child_count() == 0)
            || (in_error && !node.is_named() && !keyword)
        {
            return Some(node.start_byte());
        }
        if node.has_error() && cursor.goto_first_child() {
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                // Only keywords in error nodes: the first error node.
                return Some(first_node.unwrap_or(0));
            }
        }
    }
}

#[cfg(test)]
mod tests;
