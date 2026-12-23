use serde::{Deserialize, Serialize};
use tree_sitter::{Node, Parser, Tree};

mod convention;
mod doc;
mod env;
mod errors;
mod names;
mod path;
mod settings;
mod walk;

pub(crate) use convention::{Convention, Named};
pub(crate) use doc::Doc;
pub(crate) use env::EnvRead;
pub(crate) use errors::has_error;
pub(crate) use path::Start;
pub(crate) use settings::{Keyed, Setting};

/// The most references of one file that count (31a).
pub(crate) const REFERENCES: usize = 10_000;

/// One class, interface, trait or enum with a name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Decl {
    /// The full name, with no leading `\`: `App\Models\Order`.
    pub name: String,
    pub line: u32,
    /// The full names of `extends`.
    pub extends: Vec<String>,
    /// The PHPDoc block of the declaration (31b, D562).
    pub doc: Option<Doc>,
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

    /// The facts of a code file.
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
