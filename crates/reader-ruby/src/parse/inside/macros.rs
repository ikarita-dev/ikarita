//! The macros of a class (33h): `before_action :set_repair, only: :show`, a
//! scope, and the blocks that hold methods.

use tree_sitter::Node;

use super::super::constant::constant_path;
use super::super::{fixed_text, line_of, symbol_or_text, text};
use super::{At, Macro, Member, Walk, last_of};

impl Walk<'_> {
    /// A call with no receiver in the code of a class, and a skip of a
    /// callback in a method. True when nothing more is to read.
    pub(super) fn is_macro(&mut self, node: Node<'_>, at: At) -> bool {
        let Some(name) = node.child_by_field_name("method") else {
            return false;
        };
        let name = text(name, self.source);
        if at.method && !name.ends_with("_action") {
            return false;
        }
        let mut found = Macro {
            name: name.to_owned(),
            nesting: at.nesting,
            within: at.method.then(|| self.out.members[at.member].name.clone()),
            ..Macro::default()
        };
        if let Some(arguments) = node.child_by_field_name("arguments") {
            let mut cursor = arguments.walk();
            for argument in arguments.named_children(&mut cursor) {
                if argument.kind() == "pair" {
                    let key = argument.child_by_field_name("key");
                    let own = argument.child_by_field_name("value");
                    if let (Some(key), Some(own)) = (key, own) {
                        let key = text(key, self.source).trim_matches([':', '"', '\'']);
                        found
                            .options
                            .push((key.to_owned(), words(own, self.source)));
                    }
                } else {
                    found.args.extend(words(argument, self.source));
                }
            }
        }
        let first = found.args.first().cloned();
        let block = node.child_by_field_name("block");
        self.items += 1;
        // `validate do … end` is a method with no name of its own.
        let is_hook = !at.method
            && ["before_", "after_", "around_", "validate"]
                .iter()
                .any(|start| name.starts_with(start));
        if is_hook && first.is_none() {
            let own = format!("{name} {}", line_of(node));
            found.args.push(own.clone());
            self.out.macros.push(found);
            let member = self.member(Member {
                name: own,
                nesting: at.nesting,
                first: line_of(node),
                last: last_of(node),
                ..Member::default()
            });
            let at = At {
                member,
                method: true,
                ..at
            };
            self.field(node, "arguments", at);
            if let Some(block) = block {
                self.field(block, "body", at);
            }
            return true;
        }
        self.out.macros.push(found);
        if at.method {
            return false;
        }
        match (name, first) {
            ("scope", Some(first)) => {
                let member = self.member(Member {
                    name: format!("self.{first}"),
                    nesting: at.nesting,
                    first: line_of(node),
                    last: last_of(node),
                    scope: true,
                    ..Member::default()
                });
                let at = At {
                    member,
                    method: true,
                    ..at
                };
                self.field(node, "arguments", at);
                true
            }
            ("class_methods", _) => {
                if let Some(block) = block {
                    let at = At {
                        of_class: true,
                        ..at
                    };
                    self.field(block, "body", at);
                }
                true
            }
            ("included" | "prepended", _) => {
                if let Some(block) = block {
                    self.field(block, "body", at);
                }
                true
            }
            _ => false,
        }
    }
}

/// The symbols, the fixed texts and the constants of an argument.
fn words(node: Node<'_>, source: &str) -> Vec<String> {
    match node.kind() {
        "array" | "symbol_array" | "string_array" => {
            let mut cursor = node.walk();
            let all = node.named_children(&mut cursor);
            all.flat_map(|item| words(item, source)).collect()
        }
        "bare_symbol" => vec![text(node, source).to_owned()],
        "constant" | "scope_resolution" => constant_path(node, source).into_iter().collect(),
        "simple_symbol" => symbol_or_text(node, source).into_iter().collect(),
        _ => fixed_text(node, source).into_iter().collect(),
    }
}
