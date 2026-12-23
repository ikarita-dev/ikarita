use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::{fixed_text, line_of, text};

/// What a word of CakePHP names (31c, D567).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) enum Named {
    Table,
    Component,
    Behavior,
    /// `$this->Orders`: the default table of the controller.
    Property,
}

/// One word that CakePHP resolves by its convention: `fetchTable('Orders')`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Convention {
    pub named: Named,
    /// The word, also with a plugin: `Shop.Orders`.
    pub word: String,
    /// The call and the first word, as the code writes them.
    pub written: String,
    pub line: u32,
}

/// The word of a method call, or of a property of `$this`.
pub(super) fn convention(node: Node<'_>, source: &str) -> Option<Convention> {
    let name = text(node.child_by_field_name("name")?, source);
    let line = line_of(node);
    if node.kind() == "member_access_expression" {
        let object = node.child_by_field_name("object")?;
        let is_word = name.starts_with(|c: char| c.is_ascii_uppercase());
        return (is_word && text(object, source) == "$this").then(|| Convention {
            named: Named::Property,
            word: name.to_owned(),
            written: format!("table {name}"),
            line,
        });
    }
    let named = match name {
        "fetchTable" | "loadModel" | "belongsTo" | "hasOne" | "hasMany" | "belongsToMany" => {
            Named::Table
        }
        "get" if is_locator(node, source) => Named::Table,
        "loadComponent" => Named::Component,
        "addBehavior" => Named::Behavior,
        _ => return None,
    };
    let arguments = node.child_by_field_name("arguments")?;
    let argument = |at: u32| {
        arguments
            .named_child(at)
            .and_then(|node| node.named_child(0))
    };
    let first = fixed_text(argument(0)?, source)?;
    let word = match argument(1).and_then(|options| class_name(options, source)) {
        Some(value) => fixed_text(value, source)?,
        None => first.clone(),
    };
    let call = if name == "get" { "table" } else { name };
    Some(Convention {
        named,
        word,
        written: format!("{call} {first}"),
        line,
    })
}

/// True for `…->getTableLocator()->get(…)` and `TableRegistry::get(…)`.
fn is_locator(node: Node<'_>, source: &str) -> bool {
    if let Some(scope) = node.child_by_field_name("scope") {
        return text(scope, source).ends_with("TableRegistry");
    }
    node.child_by_field_name("object")
        .and_then(|object| object.child_by_field_name("name"))
        .is_some_and(|name| text(name, source) == "getTableLocator")
}

/// The value of the key `className` of an array.
fn class_name<'t>(array: Node<'t>, source: &str) -> Option<Node<'t>> {
    let mut cursor = array.walk();
    array.named_children(&mut cursor).find_map(|item| {
        let key = item.named_child(0)?;
        (item.kind() == "array_element_initializer"
            && fixed_text(key, source).as_deref() == Some("className"))
        .then(|| item.named_child(1))
        .flatten()
    })
}
