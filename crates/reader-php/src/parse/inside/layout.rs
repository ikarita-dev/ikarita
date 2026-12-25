//! The layout that a method of CakePHP or of Laravel chooses (33a).

use tree_sitter::Node;

use super::{CONDITIONS, Inside, Kind};
use crate::parse::members::Seen;
use crate::parse::value::HOLE;
use crate::parse::{fixed_text, text};

/// The calls of CakePHP that choose the layout.
pub(super) fn layout_call(
    node: Node<'_>,
    name: &str,
    seen: &Seen<'_, '_>,
    member: usize,
    inside: &mut Inside,
) {
    let argument = |at: u32| {
        node.child_by_field_name("arguments")
            .and_then(|list| list.named_child(at)?.named_child(0))
    };
    match name {
        "setLayout" | "layout" => {
            if let Some(value) = argument(0) {
                layout(Some(value), seen, member, inside);
            }
        }
        "disableAutoLayout" => layout(None, seen, member, inside),
        "enableAutoLayout" | "autoLayout"
            if argument(0)
                .is_some_and(|value| text(value, seen.source).eq_ignore_ascii_case("false")) =>
        {
            layout(None, seen, member, inside);
        }
        "render" => {
            if let Some(value) = argument(1) {
                layout(Some(value), seen, member, inside);
            }
        }
        _ => {}
    }
}

pub(super) fn layout(
    value: Option<Node<'_>>,
    seen: &Seen<'_, '_>,
    member: usize,
    inside: &mut Inside,
) {
    let name = match value {
        None => String::new(),
        Some(value) if matches!(value.kind(), "null" | "boolean") => String::new(),
        Some(value) => fixed_text(value, seen.source).unwrap_or_else(|| HOLE.to_string()),
    };
    let mut around = seen.above.iter().rev();
    let sometimes = around
        .by_ref()
        .take_while(|node| node.kind() != "method_declaration")
        .any(|node| CONDITIONS.contains(&node.kind()));
    let kind = if sometimes {
        Kind::MaybeLayout
    } else {
        Kind::Layout
    };
    inside.add(member, kind, name);
}
