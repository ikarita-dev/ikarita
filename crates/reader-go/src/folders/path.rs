//! The path of a Go expression (28a, D713): its fixed text or its fixed start, through `+`, `filepath.Join`, `fmt.Sprintf` and the names of the function and of the file, at most 4.

use std::collections::HashSet;

use ikarita_model::whole_folder;
use tree_sitter::Node;

use super::Look;
use crate::address::format_start;
use crate::patterns::{items, string_literal, text};

/// The most names that one path follows (28a, D542).
pub(super) const NAMES: usize = 4;

impl<'t> Look<'t> {
    /// The path of an expression, and whether the code adds names to it;
    /// `None` when its start is not fixed.
    pub(super) fn path(&self, node: Node<'t>) -> Option<(String, bool)> {
        let (text, open) = self.start(node, &mut HashSet::new())?;
        if open {
            return Some((whole_folder(&text).to_owned(), true));
        }
        // A glob stops at its first piece with a sign (28a).
        let Some(at) = text.find(['*', '?', '[', '{']) else {
            return Some((text, false));
        };
        Some((whole_folder(&text[..at]).to_owned(), false))
    }

    fn start(&self, node: Node<'t>, names: &mut HashSet<&'t str>) -> Option<(String, bool)> {
        match node.kind() {
            "interpreted_string_literal" | "raw_string_literal" => {
                Some((string_literal(node, self.source)?, false))
            }
            "parenthesized_expression" => self.start(node.named_child(0)?, names),
            "identifier" => {
                let name = text(node, self.source);
                if names.len() >= NAMES || !names.insert(name) {
                    return None;
                }
                self.start(self.binding(node, name)?.1, names)
            }
            "binary_expression" => {
                let operator = node.child_by_field_name("operator")?;
                if text(operator, self.source) != "+" {
                    return None;
                }
                let left = self.start(node.child_by_field_name("left")?, names)?;
                if left.1 {
                    return Some(left);
                }
                let right = self.start(node.child_by_field_name("right")?, names);
                Some(match right {
                    Some((right, open)) => (left.0 + &right, open),
                    None => (left.0, true),
                })
            }
            "call_expression" => {
                let (package, name) = self.named(node)?;
                let arguments = items(node.child_by_field_name("arguments")?);
                let mut arguments = arguments.into_iter();
                match (package, name) {
                    ("path/filepath" | "path", "Join") => {
                        let (mut whole, mut open) = self.start(arguments.next()?, names)?;
                        for next in arguments {
                            if open {
                                break;
                            }
                            if !whole.is_empty() {
                                whole.push('/');
                            }
                            match self.start(next, names) {
                                Some((next, more)) => {
                                    whole.push_str(next.trim_start_matches('/'));
                                    open = more;
                                }
                                None => open = true,
                            }
                        }
                        Some((whole, open))
                    }
                    ("path/filepath" | "path", "Clean" | "FromSlash" | "Abs")
                    | ("strings", "TrimSuffix" | "TrimSpace") => {
                        self.start(arguments.next()?, names)
                    }
                    ("fmt", "Sprintf") => {
                        let format = string_literal(arguments.next()?, self.source)?;
                        let (start, complete) = format_start(&format);
                        if start.is_empty() && !complete {
                            let (start, _) = self.start(arguments.next()?, names)?;
                            return Some((start + "/", true));
                        }
                        Some((start, !complete))
                    }
                    _ => None,
                }
            }
            _ => None,
        }
    }
}
