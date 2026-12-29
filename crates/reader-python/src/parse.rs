use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet};

use ikarita_model::{CODE_LIMIT, CodeParser};
use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser, Tree};

use crate::notebook;
use crate::paths::is_notebook;
use crate::request::Outline;

mod address;
mod calls;
mod classes;
mod collect;
mod databases;
mod doc;
mod env;
mod errors;
mod expr;
mod jobs;
mod names;
mod nodes;
mod path;
mod reads;
mod refs;
mod returns;
mod script;
mod sets;
mod settings;
mod setup;
mod top;
mod walk;
mod web;

pub(crate) use address::Addresses;
pub(crate) use classes::Class;
pub(crate) use databases::{EngineWord, How, engine_word};
pub(crate) use doc::{Doc, docstring};
pub(crate) use env::EnvRead;
pub(crate) use errors::has_error;
pub(crate) use expr::{Call, Expr, HOLE};
pub(crate) use jobs::{Planned, Timer};
pub(crate) use names::imported;
use nodes::kind;
pub(crate) use nodes::kind as node_kind;
pub(crate) use path::FilePath;
pub(crate) use reads::{FoundRead, ReadFrom};
pub(crate) use refs::{RefKind, StringRef};
pub(crate) use settings::Setting;
pub(crate) use setup::{Setup, script};
pub(crate) use web::{Act, Function, Set, Web};

/// The most references of one file that count (32e).
pub(crate) const REFERENCES: usize = 10_000;

/// What one import names.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Named {
    /// `import a.b`.
    Module,
    /// `from a import b, c`: the names as the module has them.
    Names(Vec<String>),
    /// `from a import *`.
    Star,
}

/// One import of a module (32c).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Import {
    /// The dotted name after the dots of a relative import; it can be empty.
    pub module: String,
    /// The number of dots of a relative import.
    pub level: u32,
    pub named: Named,
    pub line: u32,
}

/// What gives a name at the top level of a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Bind {
    /// The file defines it: a class, a function or a value.
    Own,
    /// An import of the list, and the name in its module.
    Import(usize, String),
}

/// What a file makes, for the word of its App and of itself (32a, 32b).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) enum Made {
    FastApi,
    Flask,
    McpServer,
    Gradio,
    Airflow,
    Router,
    Blueprint,
}

/// One folder that the code serves (32b, D617).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Served {
    pub path: FilePath,
    pub at: String,
}

/// What the reader takes from one code file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PyFile {
    /// The docstring of the module.
    pub doc: Option<Doc>,
    pub imports: Vec<Import>,
    /// The names of the top level.
    pub binds: BTreeMap<String, Bind>,
    /// The star imports of the top level, in their order.
    pub stars: Vec<usize>,
    /// The names of `Base = declarative_base()`.
    pub table_base: Vec<String>,
    /// `__all__`, when it is a fixed list.
    pub all: Option<Vec<String>>,
    /// True when the file has only a docstring, imports and names such as
    /// `__version__` (32b, D615).
    pub quiet: bool,
    /// The classes of the top level.
    pub classes: Vec<Class>,
    pub made: BTreeSet<Made>,
    /// The names in strings that a framework resolves (32c, D623).
    pub refs: Vec<StringRef>,
    pub settings: Vec<Setting>,
    pub engines: Vec<EngineWord>,
    pub served: Vec<Served>,
    pub env: Vec<EnvRead>,
    /// The services of AWS that a call of `boto3` names.
    pub aws: Vec<(String, u32)>,
    /// The first line that loads a model from Hugging Face.
    pub pretrained: Option<u32>,
    /// The call `setup(…)` of a `setup.py`.
    pub setup: Option<Setup>,
    /// The packages of `# /// script`.
    pub script: Vec<(String, u32)>,
    /// `DJANGO_SETTINGS_MODULE` of a `manage.py`.
    pub settings_module: Option<String>,
    /// The first dynamic import whose module is not a fixed text.
    pub dynamic: Option<u32>,
    /// What it says about routes, commands, tools and templates (32f).
    pub web: Web,
    pub addresses: Addresses,
    /// The paths that it reads (32g), and the first read whose path is not
    /// a fixed text.
    pub reads: Vec<FoundRead>,
    pub read_dynamic: Option<u32>,
    /// The names of the top level that hold a path, for the other files.
    pub paths: BTreeMap<String, FilePath>,
    /// The ports that a program of the file listens on.
    pub ports: Vec<u16>,
    /// The schedules that it declares (32g).
    pub jobs: Vec<Planned>,
    pub partial: bool,
    /// True for a notebook of another language.
    pub foreign: bool,
    /// True when the file has more references than `REFERENCES`.
    pub over: bool,
    /// Its functions for the path of a request (33k).
    #[serde(default)]
    pub outline: Outline,
}

/// The parser of the reader; one for each run.
pub(crate) struct PyParser {
    parser: Parser,
}

impl PyParser {
    pub(crate) fn tree(&mut self, source: &str) -> Option<Tree> {
        self.parser.parse(source, None)
    }
}

impl CodeParser for PyParser {
    type File = PyFile;
    type Script = ();

    const LANGUAGE: &'static str = "Python";

    fn new() -> Result<Self, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_python::LANGUAGE.into())
            .map_err(|error| format!("the grammar of Python cannot be loaded: {error}"))?;
        Ok(PyParser { parser })
    }

    fn limit(path: &str) -> u64 {
        if is_notebook(path) {
            notebook::LIMIT
        } else {
            CODE_LIMIT
        }
    }

    fn source<'t>(&mut self, path: &str, text: &'t str) -> Option<Cow<'t, str>> {
        if !is_notebook(path) {
            return Some(Cow::Borrowed(text));
        }
        let is_good = |cell: &str| self.tree(cell).is_some_and(|tree| !has_error(&tree, cell));
        notebook::text(text, is_good).map(Cow::Owned)
    }

    fn code(&mut self, source: &str) -> PyFile {
        if let Some((head, code)) = notebook::split(source) {
            let file = self.code(&code);
            // A notebook shows how something works: it serves no route and
            // starts no job of the app (D638).
            return PyFile {
                doc: head.doc,
                partial: file.partial || head.partial,
                foreign: head.foreign,
                quiet: false,
                web: Web::default(),
                jobs: Vec::new(),
                made: BTreeSet::new(),
                refs: Vec::new(),
                settings: Vec::new(),
                ports: Vec::new(),
                setup: None,
                outline: Outline::default(),
                ..file
            };
        }
        self.tree(source).map_or_else(
            || PyFile {
                partial: true,
                ..PyFile::default()
            },
            |tree| walk::facts_of(&tree, source),
        )
    }

    fn script(&mut self, _source: &str) {}
}

/// The line (from 1) of a node.
pub(crate) fn line_of(node: Node<'_>) -> u32 {
    u32::try_from(node.start_position().row).map_or(u32::MAX, |row| row.saturating_add(1))
}

/// The text of a node.
pub(crate) fn text<'a>(node: Node<'_>, source: &'a str) -> &'a str {
    source.get(node.byte_range()).unwrap_or_default()
}

/// The named children of a node, without its comments.
pub(crate) fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    node.named_children(&mut cursor)
        .filter(|child| kind(*child) != "comment")
        .collect()
}

/// An expression without the brackets around it.
pub(crate) fn bare(mut node: Node<'_>) -> Node<'_> {
    while kind(node) == "parenthesized_expression" {
        match children(node).first() {
            Some(inner) => node = *inner,
            None => break,
        }
    }
    node
}

/// The value of a string with no variable, no escape and no `b` before it;
/// strings that stand side by side are one. `None` for each other node.
pub(crate) fn fixed_text(node: Node<'_>, source: &str) -> Option<String> {
    let node = bare(node);
    let mut value = String::new();
    let parts = match kind(node) {
        "string" => vec![node],
        "concatenated_string" => children(node),
        _ => return None,
    };
    for part in parts {
        let mut cursor = part.walk();
        for child in part.children(&mut cursor) {
            match kind(child) {
                "string_start" if text(child, source).to_ascii_lowercase().contains('b') => {
                    return None;
                }
                "string_start" | "string_end" => {}
                "string_content" if child.named_child_count() == 0 => {
                    value.push_str(text(child, source));
                }
                _ => return None,
            }
        }
    }
    Some(value)
}

/// The arguments of a call: by place, and by name.
pub(crate) struct Arguments<'t, 's> {
    pub plain: Vec<Node<'t>>,
    pub named: Vec<(&'s str, Node<'t>)>,
}

impl<'t> Arguments<'t, '_> {
    /// The argument with one of the names.
    pub(crate) fn of(&self, names: &[&str]) -> Option<Node<'t>> {
        self.named
            .iter()
            .find(|(name, _)| names.contains(name))
            .map(|(_, value)| *value)
    }

    /// The argument at the place, else with one of the names.
    pub(crate) fn at(&self, place: usize, names: &[&str]) -> Option<Node<'t>> {
        self.plain.get(place).copied().or_else(|| self.of(names))
    }
}

pub(crate) fn arguments<'t, 's>(call: Node<'t>, source: &'s str) -> Arguments<'t, 's> {
    let mut found = Arguments {
        plain: Vec::new(),
        named: Vec::new(),
    };
    let Some(list) = call.child_by_field_name("arguments") else {
        return found;
    };
    for argument in children(list) {
        if kind(argument) != "keyword_argument" {
            found.plain.push(argument);
        } else if let (Some(name), Some(value)) = (
            argument.child_by_field_name("name"),
            argument.child_by_field_name("value"),
        ) {
            found.named.push((text(name, source), value));
        }
    }
    found
}

#[cfg(test)]
mod tests;
#[cfg(test)]
mod value_tests;
#[cfg(test)]
mod web_tests;
