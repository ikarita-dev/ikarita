use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser, Tree};

mod address;
mod annotation;
mod asks;
mod calls;
mod collect;
mod convention;
mod doc;
mod env;
mod errors;
mod eval;
mod inside;
mod members;
mod names;
mod path;
mod reads;
mod script;
mod setting_names;
mod settings;
mod value;
mod walk;

pub(crate) use address::{FoundAddress, LocalAddress};
pub(crate) use asks::{Ask, Join, is_builder};
pub(crate) use convention::{Convention, Named};
pub(crate) use doc::Doc;
pub(crate) use env::EnvRead;
pub(crate) use errors::has_error;
pub(crate) use inside::{Inside, Kind as SiteKind, Member};
pub(crate) use members::{Attribute, Method, REST_BUNDLE, Recurring, ViewCall};
pub(crate) use path::Start;
pub(crate) use reads::{FoundRead, ReadFrom};
pub(crate) use script::Script;
pub(crate) use settings::{Keyed, Setting};
pub(crate) use value::{Base, Chain, HOLE, Link, Root, Value, argument};

/// The most references of one file that count (31a).
pub(crate) const REFERENCES: usize = 10_000;

/// One class, interface, trait or enum with a name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Decl {
    /// The full name, with no leading `\`: `App\Models\Order`.
    pub name: String,
    pub line: u32,
    /// True for an abstract class, and for each declaration that is no
    /// class: it answers no route and is no command.
    pub is_abstract: bool,
    /// The full names of `extends`.
    pub extends: Vec<String>,
    /// The PHPDoc block of the declaration (31b, D562).
    pub doc: Option<Doc>,
    pub methods: Vec<Method>,
    pub attributes: Vec<Attribute>,
    /// The texts that name a command, with their member (31e, D579).
    pub texts: Vec<(String, String)>,
}

/// One class name of the file, with its full name (31c, D565).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ClassRef {
    pub name: String,
    /// The line of its `use`; with none, of the first such name.
    pub line: u32,
    /// True when a `use` names it.
    pub imported: bool,
    /// True when the code names it outside its `use` and `extends`.
    pub used: bool,
}

/// One call of a function by its name (31c, D568).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Call {
    /// The full names that PHP tries, in order, in lowercase: a function
    /// has no case.
    pub names: Vec<String>,
    /// The name as the code writes it.
    pub written: String,
    pub line: u32,
}

/// One `require` or `include` with a fixed path (31c, D569).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Require {
    pub start: Start,
    pub path: String,
    pub line: u32,
}

/// What the reader takes from one code file.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct PhpFile {
    pub decls: Vec<Decl>,
    /// What each method names (33b).
    pub inside: Inside,
    pub classes: Vec<ClassRef>,
    /// The full names of the functions that the file declares, in
    /// lowercase.
    pub functions: Vec<String>,
    pub calls: Vec<Call>,
    pub requires: Vec<Require>,
    /// The words that CakePHP resolves by its convention (31c, D567).
    pub conventions: Vec<Convention>,
    /// The reads of an environment variable (31c, D574).
    pub env: Vec<EnvRead>,
    /// The engine and the line of each `new PDO(…)` with a fixed text.
    pub pdo: Vec<(String, u32)>,
    /// The settings of a file that returns an array (31c, D573).
    pub settings: Vec<Keyed>,
    /// The first keys of that array, with any value (33a, "The settings").
    pub setting_words: Vec<String>,
    pub views: Vec<ViewCall>,
    /// The settings that the file reads: the first word of each key, and
    /// its first line (33a, "The settings").
    pub uses_settings: Vec<(String, u32)>,
    /// The names of the constants that the file makes, and those that it
    /// names, each at its first line.
    pub defines: Vec<String>,
    pub constants: Vec<(String, u32)>,
    /// The words and the classes of `$commands->add('x', X::class)`.
    pub added: Vec<(String, String)>,
    /// The recurring messages of a schedule of Symfony (31f).
    pub recurring: Vec<Recurring>,
    pub addresses: Vec<FoundAddress>,
    /// The first line of an address whose host is not a fixed text.
    pub host_dynamic: Option<u32>,
    pub locals: Vec<LocalAddress>,
    /// The paths that the file reads (31f, D583).
    pub reads: Vec<FoundRead>,
    /// The first line of a read whose path is not a fixed text.
    pub read_dynamic: Option<u32>,
    /// The first line of a `require` whose path is not a fixed text.
    pub dynamic: Option<u32>,
    /// The first PHPDoc block of the file before any code (31b, step 3).
    pub doc: Option<Doc>,
    /// True when the tree has an error (31a, D558).
    pub partial: bool,
    /// True when the file has more references than `REFERENCES`.
    pub over: bool,
}

/// The parser of the reader; one for each run.
pub(crate) struct PhpParser {
    parser: Parser,
}

impl PhpParser {
    /// The parser with the grammar of PHP.
    ///
    /// # Errors
    ///
    /// A text when the grammar does not fit the library: a defect.
    pub(crate) fn new() -> Result<Self, String> {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_php::LANGUAGE_PHP.into())
            .map_err(|error| format!("the grammar of PHP cannot be loaded: {error}"))?;
        Ok(PhpParser { parser })
    }

    pub(crate) fn tree(&mut self, source: &str) -> Option<Tree> {
        self.parser.parse(source, None)
    }

    /// The calls of a file of routes, commands or providers.
    pub(crate) fn script(&mut self, source: &str) -> Script {
        self.tree(source).map_or_else(
            || Script {
                partial: true,
                ..Script::default()
            },
            |tree| script::script(&tree, source),
        )
    }

    /// The facts of a code file, and its calls from the same tree.
    pub(crate) fn both(&mut self, source: &str, calls: bool) -> (PhpFile, Option<Script>) {
        let Some(tree) = self.tree(source) else {
            return (self.code(source), calls.then(|| self.script(source)));
        };
        let script = calls.then(|| script::script(&tree, source));
        (walk::facts_of(&tree, source), script)
    }

    /// The facts of a code file.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn code(&mut self, source: &str) -> PhpFile {
        self.tree(source).map_or_else(
            || PhpFile {
                partial: true,
                ..PhpFile::default()
            },
            |tree| walk::facts_of(&tree, source),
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

/// The value of a string with no variable and no escape; `None` for each
/// other node.
pub(crate) fn fixed_text(node: Node<'_>, source: &str) -> Option<String> {
    if !matches!(node.kind(), "string" | "encapsed_string") {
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

#[cfg(test)]
mod tests;

#[cfg(test)]
mod script_tests;
