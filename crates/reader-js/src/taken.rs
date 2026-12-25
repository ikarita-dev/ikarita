//! The names that a file takes from another one, and the names that it gives to an element of JSX: they say which code calls a server action.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{JsFile, fixed_text, line_of, text};

/// One name of an import that is no type.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Taken {
    /// The module as the code writes it.
    pub module: String,
    /// The name in the module; `default` for the default one.
    pub name: String,
    /// The name in this file.
    pub local: String,
    pub line: u32,
}

/// `<RepairForm action={startRepair} />`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Given {
    /// The element as the code writes it.
    pub element: String,
    /// The name in this file that the attribute gives.
    pub local: String,
    pub line: u32,
}

/// The names of one import statement.
pub(crate) fn import(node: Node<'_>, module: Node<'_>, source: &str, file: &mut JsFile) {
    let is_type = |node: Node<'_>| node.child(0).is_some_and(|own| own.kind() == "type");
    let mut cursor = node.walk();
    let Some(clause) = node
        .named_children(&mut cursor)
        .find(|own| own.kind() == "import_clause")
    else {
        return;
    };
    let has_type = node.child(1).is_some_and(|own| own.kind() == "type");
    let Some(module) = fixed_text(module, source).filter(|_| !has_type) else {
        return;
    };
    let mut push = |name: &str, local: &str, line: u32| {
        file.taken.push(Taken {
            module: module.clone(),
            name: name.to_owned(),
            local: local.to_owned(),
            line,
        });
    };
    let mut cursor = clause.walk();
    for own in clause.named_children(&mut cursor) {
        if own.kind() == "identifier" {
            push("default", text(own, source), line_of(own));
        }
        if own.kind() == "namespace_import"
            && let Some(name) = own.named_child(0)
        {
            push(crate::blocks::ALL, text(name, source), line_of(own));
        }
        if own.kind() != "named_imports" {
            continue;
        }
        let mut inner = own.walk();
        for item in own.named_children(&mut inner) {
            let Some(name) = item.child_by_field_name("name").filter(|_| !is_type(item)) else {
                continue;
            };
            let local = item.child_by_field_name("alias").unwrap_or(name);
            push(text(name, source), text(local, source), line_of(item));
        }
    }
}

/// The name that an attribute gives: `{name}`, or `{name.bind(null, id)}`.
pub(crate) fn attribute(node: Node<'_>, source: &str, file: &mut JsFile) {
    let value = node
        .named_child(1)
        .filter(|own| own.kind() == "jsx_expression")
        .and_then(|own| own.named_child(0));
    let name = value.and_then(|own| match own.kind() {
        "identifier" => Some(own),
        "call_expression" => own
            .child_by_field_name("function")
            .filter(|own| own.kind() == "member_expression")
            .filter(|own| {
                let method = own.child_by_field_name("property");
                method.is_some_and(|own| text(own, source) == "bind")
            })
            .and_then(|own| own.child_by_field_name("object"))
            .filter(|own| own.kind() == "identifier"),
        _ => None,
    });
    let element = node
        .parent()
        .and_then(|own| own.child_by_field_name("name"));
    if let (Some(name), Some(element)) = (name, element) {
        file.given.push(Given {
            element: text(element, source).to_owned(),
            local: text(name, source).to_owned(),
            line: line_of(node),
        });
    }
}
