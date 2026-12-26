//! The associations of a model and the methods of a file (27e, "The
//! associations", "The routes"): each `belongs_to`, `has_one`,
//! `has_many` and `has_and_belongs_to_many` with a symbol, and the line
//! of each `def`, where a route places its action.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// The macros of an association, and true for a macro that names many.
const MACROS: [(&str, bool); 4] = [
    ("belongs_to", false),
    ("has_one", false),
    ("has_many", true),
    ("has_and_belongs_to_many", true),
];

/// One association.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Association {
    /// The macro (`has_many`).
    pub macro_name: String,
    /// The symbol (`line_items`).
    pub name: String,
    /// True for `has_many` and `has_and_belongs_to_many`.
    pub many: bool,
    /// The fixed text of `class_name:`.
    pub class_name: Option<String>,
    /// True when the class cannot be known: `polymorphic: true`, or a
    /// `class_name:` that is not a fixed text.
    pub unknown: bool,
    pub line: u32,
    /// The index of its nesting in `RbFile::nestings`.
    pub nesting: u32,
}

/// One `def` with its name, its line and its last line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Def {
    pub name: String,
    pub line: u32,
    pub last: u32,
    /// True when each way through it ends in a redirect, a head,
    /// data or another view: never in the view with its name.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub redirects: bool,
}

/// The association of a call with no receiver, or `None`.
pub(super) fn association(
    method: &str,
    arguments: Option<Node<'_>>,
    source: &str,
    line: u32,
    nesting: u32,
) -> Option<Association> {
    let (macro_name, many) = MACROS.iter().find(|(name, _)| *name == method)?;
    let arguments = arguments?;
    let first = arguments.named_child(0)?;
    if first.kind() != "simple_symbol" {
        return None;
    }
    let mut found = Association {
        macro_name: (*macro_name).to_owned(),
        name: text(first, source).trim_start_matches(':').to_owned(),
        many: *many,
        class_name: None,
        unknown: false,
        line,
        nesting,
    };
    let mut cursor = arguments.walk();
    for pair in arguments.named_children(&mut cursor) {
        if pair.kind() != "pair" {
            continue;
        }
        let key = pair
            .child_by_field_name("key")
            .map(|key| text(key, source).trim_matches(':'))
            .unwrap_or_default();
        let Some(value) = pair.child_by_field_name("value") else {
            continue;
        };
        match key {
            "class_name" => {
                let name = match value.kind() {
                    "simple_symbol" => Some(text(value, source).trim_start_matches(':').to_owned()),
                    _ => fixed_text(value, source),
                };
                found.unknown |= name.is_none();
                found.class_name = name;
            }
            "polymorphic" => found.unknown |= value.kind() == "true",
            _ => {}
        }
    }
    Some(found)
}

/// The `def` of a `method` node (`def show`), not `def self.x`.
pub(super) fn def(node: Node<'_>, source: &str) -> Option<Def> {
    let name = node.child_by_field_name("name")?;
    Some(Def {
        name: text(name, source).to_owned(),
        line: line_of(node),
        last: u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row.saturating_add(1)),
        redirects: super::redirects::always(node, source),
    })
}
