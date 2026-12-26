//! The layout that the code of a controller asks for (33h): `layout false,
//! only: :index` in the class, and `render layout: false` in an action.

use tree_sitter::Node;

use super::super::{fixed_text, symbol_or_text, text, texts_of};
use super::option;

/// The layout that a call of `render` names; no text for none.
pub(super) fn asked_layout(arguments: Node<'_>, source: &str) -> Option<String> {
    let own = option(arguments, "layout", source)?;
    match own.kind() {
        "false" | "nil" => Some(String::new()),
        _ => fixed_text(own, source),
    }
}

/// The method of `render layout: false`: a call that says only how to show
/// the view of its action.
pub(super) fn own_view(call: Node<'_>, arguments: Node<'_>, source: &str) -> Option<String> {
    let mut cursor = arguments.walk();
    let mut all = arguments.named_children(&mut cursor);
    let how = [
        "layout",
        "status",
        "formats",
        "content_type",
        "locals",
        "variants",
        "handlers",
        "assigns",
    ];
    let is_how = |own: Node<'_>| {
        let key = own.child_by_field_name("key");
        key.is_some_and(|key| how.contains(&text(key, source).trim_matches(':')))
    };
    if !all.all(is_how) {
        return None;
    }
    let mut outer = call.parent();
    while let Some(own) = outer {
        if own.kind() == "method" {
            return Some(text(own.child_by_field_name("name")?, source).to_owned());
        }
        outer = own.parent();
    }
    None
}

/// The actions that the layout of a class is for: `None` when the code does
/// not say them.
pub(super) fn covered(arguments: Node<'_>, source: &str) -> Option<Option<(bool, Vec<String>)>> {
    let mut cursor = arguments.walk();
    let options: Vec<Node<'_>> = arguments.named_children(&mut cursor).skip(1).collect();
    let [own] = options.as_slice() else {
        return options.is_empty().then_some(None);
    };
    let is_only = match text(own.child_by_field_name("key")?, source).trim_matches(':') {
        "only" => true,
        "except" => false,
        _ => return None,
    };
    let names = own.child_by_field_name("value")?;
    let names = match symbol_or_text(names, source) {
        Some(name) => vec![name],
        None => symbols_of(names, source)?,
    };
    Some(Some((is_only, names)))
}

/// `[:index, :show]` and `%i[index show]`.
fn symbols_of(node: Node<'_>, source: &str) -> Option<Vec<String>> {
    if node.kind() != "symbol_array" {
        return texts_of(node, source);
    }
    let mut cursor = node.walk();
    let all = node.named_children(&mut cursor);
    Some(all.map(|own| text(own, source).to_owned()).collect())
}
