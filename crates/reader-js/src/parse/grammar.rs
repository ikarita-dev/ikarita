//! The parsers of the reader and the grammar of a text (19a, "The
//! parser"; 25a, "The language of a block"; D378).

use tree_sitter::{Language, Parser, Tree};

use super::{JsFile, facts_of, tagged};

/// The three parsers of the reader; one for each run.
pub(crate) struct JsParser {
    javascript: Parser,
    typescript: Parser,
    tsx: Parser,
}

fn parser(language: Language, name: &str) -> Result<Parser, String> {
    let mut parser = Parser::new();
    parser
        .set_language(&language)
        .map_err(|error| format!("the grammar of {name} cannot be loaded: {error}"))?;
    Ok(parser)
}

impl JsParser {
    /// The parsers with their grammars.
    ///
    /// # Errors
    ///
    /// A text when a grammar does not fit the library: a defect.
    pub(crate) fn new() -> Result<Self, String> {
        Ok(JsParser {
            javascript: parser(tree_sitter_javascript::LANGUAGE.into(), "JavaScript")?,
            typescript: parser(
                tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into(),
                "TypeScript",
            )?,
            tsx: parser(tree_sitter_typescript::LANGUAGE_TSX.into(), "TSX")?,
        })
    }

    /// The facts of a file by the grammar of its extension.
    pub(crate) fn read(&mut self, path: &str, source: &str) -> JsFile {
        self.read_as(Grammar::of_path(path), source)
    }

    /// The facts of a text by a grammar. A JavaScript text with an error
    /// is parsed again with TSX, which reads the simple forms of Flow; the
    /// second tree counts when it has no error (19a).
    pub(crate) fn read_as(&mut self, grammar: Grammar, source: &str) -> JsFile {
        self.typed_tree(grammar, source).map_or_else(
            || JsFile {
                partial: true,
                ..JsFile::default()
            },
            |tree| facts_of(&tree, source),
        )
    }

    /// The tree of a text by a grammar, which also reads a template with a
    /// type before it (D1109).
    fn typed_tree(&mut self, grammar: Grammar, source: &str) -> Option<Tree> {
        let tree = self.tree(grammar, source)?;
        if grammar == Grammar::JavaScript {
            return Some(tree);
        }
        let mut types = tagged::types(source);
        types.retain(|own| self.is_type(&source[own.clone()]));
        if types.is_empty() {
            return Some(tree);
        }
        let first = self.tree(grammar, &tagged::without(source, &types))?;
        let all = types.len();
        types.retain(|own| tagged::is_of_a_template(&first, own));
        match types.len() {
            0 => Some(tree),
            sure if sure == all => Some(first),
            _ => self.tree(grammar, &tagged::without(source, &types)),
        }
    }

    /// True when the text `<…>` can only be types: `<Room[]>`.
    fn is_type(&mut self, text: &str) -> bool {
        let tree = self.typescript.parse(format!("let a: A{text};"), None);
        tree.is_some_and(|tree| !tree.root_node().has_error())
    }

    /// The tree of a text by a grammar, as the grammar gives it. The hash of
    /// the code of a description uses it (29a), so it must not change.
    pub(crate) fn tree(&mut self, grammar: Grammar, source: &str) -> Option<Tree> {
        match grammar {
            Grammar::Tsx => self.tsx.parse(source, None),
            Grammar::TypeScript => self.typescript.parse(source, None),
            Grammar::JavaScript => {
                let tree = self.javascript.parse(source, None);
                if tree
                    .as_ref()
                    .is_some_and(|tree| tree.root_node().has_error())
                {
                    match self.tsx.parse(source, None) {
                        Some(second) if !second.root_node().has_error() => Some(second),
                        _ => tree,
                    }
                } else {
                    tree
                }
            }
        }
    }
}

/// The grammar of the parser for a text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Grammar {
    /// JavaScript, with the second parse in TSX of 19a.
    JavaScript,
    TypeScript,
    Tsx,
}

impl Grammar {
    /// The grammar of a code file by its extension.
    pub(crate) fn of_path(path: &str) -> Self {
        match crate::paths::extension(path) {
            Some("tsx") => Grammar::Tsx,
            Some("ts" | "mts" | "cts") => Grammar::TypeScript,
            _ => Grammar::JavaScript,
        }
    }
}
