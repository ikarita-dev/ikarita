//! What the code around a `save` says of the record (33h): the one in
//! `unless new_record?` is in the database, so no callback of a new record
//! runs.

use tree_sitter::Node;

use super::super::text;

/// `Some(true)` for a `save` that runs only for a new record, `Some(false)`
/// for one that never does.
pub(super) fn is_new(save: Node<'_>, source: &str) -> Option<bool> {
    let record = save.child_by_field_name("receiver");
    let record = record.map_or("self", |own| text(own, source));
    let mut inner = save;
    while let Some(outer) = inner.parent() {
        let turned = match outer.kind() {
            "method" | "singleton_method" | "class" | "module" => return None,
            "if" | "if_modifier" => Some(false),
            "unless" | "unless_modifier" => Some(true),
            _ => None,
        };
        if let Some(turned) = turned
            && let Some(condition) = outer.child_by_field_name("condition")
            && let Some(new) = says_new(condition, record, source)
        {
            let is = |field: &str| outer.child_by_field_name(field) == Some(inner);
            if is("consequence") || is("body") {
                return Some(new != turned);
            }
            if is("alternative") && inner.kind() == "else" {
                return Some(new == turned);
            }
        }
        inner = outer;
    }
    None
}

/// True for a `save` with the option `validate: false`.
pub(super) fn is_unchecked(save: Node<'_>, source: &str) -> bool {
    let Some(arguments) = save.child_by_field_name("arguments") else {
        return false;
    };
    let mut cursor = arguments.walk();
    arguments.named_children(&mut cursor).any(|own| {
        let is = |field: &str, word: &str| {
            let found = own.child_by_field_name(field);
            found.is_some_and(|found| text(found, source).trim_matches(':') == word)
        };
        own.kind() == "pair" && is("key", "validate") && is("value", "false")
    })
}

/// `new_record?`, `!repair.persisted?`: what a condition says of a record
/// when it is true.
fn says_new(condition: Node<'_>, record: &str, source: &str) -> Option<bool> {
    let written = text(condition, source).trim();
    let (written, not) = match written.strip_prefix('!') {
        Some(rest) => (rest, true),
        None => (written, false),
    };
    let (own, name) = written.rsplit_once('.').unwrap_or(("self", written));
    let new = match name {
        "new_record?" => true,
        "persisted?" => false,
        _ => return None,
    };
    (own == record).then_some(new != not)
}

#[cfg(test)]
mod tests {
    use crate::parse::{RbParser, Root};

    /// What each `save` of a method says.
    fn saves(body: &str) -> Vec<Option<bool>> {
        let source = format!("class Repair\n  def close\n{body}\n  end\nend\n");
        let file = RbParser::new().expect("parser").code(&source);
        let members = file.inside.members.iter();
        let chains = members.flat_map(|own| &own.chains);
        let mut found = Vec::new();
        for chain in chains {
            let root = match &chain.root {
                Root::Name(link) => Some(link),
                _ => None,
            };
            let links = root.into_iter().chain(&chain.links);
            found.extend(links.filter(|own| own.name == "save").map(|own| own.new));
        }
        found
    }

    #[test]
    fn a_condition_around_a_save_says_if_the_record_is_new() {
        let cases = [
            (
                "unless new_record?\nsave(validate: false)\nend",
                Some(false),
            ),
            ("save if persisted?", Some(false)),
            ("self.save if self.new_record?", Some(true)),
            ("bike.save if !bike.new_record?", Some(false)),
            ("if new_record?\nputs 1\nelse\nsave\nend", Some(false)),
            ("bike.save unless new_record?", None),
            ("save if new_record? || late?", None),
            ("save", None),
        ];
        for (body, new) in cases {
            assert_eq!(saves(body), [new], "{body}");
        }
    }
}
