//! The path of a constant (27c): `Billing::Refund`, as the code writes it.

use tree_sitter::Node;

use super::text;

/// The text of a constant path (`Order`, `Billing::Refund`, `::Order`);
/// `None` when a scope is not a constant (`self.class::X`).
pub(super) fn constant_path(node: Node<'_>, source: &str) -> Option<String> {
    let mut names: Vec<&str> = Vec::new();
    let mut current = node;
    let top = loop {
        match current.kind() {
            "constant" => {
                names.push(text(current, source));
                break false;
            }
            "scope_resolution" => {
                let name = current.child_by_field_name("name")?;
                if name.kind() != "constant" {
                    return None;
                }
                names.push(text(name, source));
                match current.child_by_field_name("scope") {
                    None => break true,
                    Some(scope) => current = scope,
                }
            }
            _ => return None,
        }
    };
    names.reverse();
    let path = names.join("::");
    Some(if top { format!("::{path}") } else { path })
}
