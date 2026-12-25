//! The expressions of a function body.

use std::collections::HashMap;

use tree_sitter::Node;

use super::body::{Body, DEEPEST};
use super::types::{results, type_of};
use super::{At, Closure, Step, TypeText};
use crate::patterns::{field_children, items, line, string_literal, text};

/// The longest text that is no SQL: a path or the name of a template.
const SHORT: usize = 120;

/// The longest part of an SQL text.
const LONG: usize = 1 << 16;

impl Body<'_> {
    /// An expression, and the number of its value.
    pub(super) fn expr(&mut self, node: Node<'_>, depth: usize) -> Option<At> {
        if depth > DEEPEST {
            self.over = true;
            return None;
        }
        let field = |name: &str| node.child_by_field_name(name);
        match node.kind() {
            "identifier" => {
                let name = text(node, self.source);
                match self.variable(name) {
                    Some(at) => Some(at),
                    None if matches!(name, "nil" | "true" | "false" | "_" | "iota") => None,
                    None => Some(self.push(Step::Name(name.to_owned()))),
                }
            }
            "interpreted_string_literal" | "raw_string_literal" => {
                let value = string_literal(node, self.source)?;
                let is_part = self.in_sql && value.len() <= LONG;
                let keep = is_part || value.len() <= SHORT || ikarita_model::sql::is_sql(&value);
                keep.then(|| self.push(Step::Text(value, line(node))))
            }
            "parenthesized_expression" => self.expr(*items(node).first()?, depth + 1),
            "unary_expression" => {
                let own = self.expr(field("operand")?, depth + 1)?;
                let takes = field("operator").is_some_and(|own| text(own, self.source) == "<-");
                Some(if takes {
                    self.push(Step::Element(own, None))
                } else {
                    own
                })
            }
            "binary_expression" => {
                let both = [field("left")?, field("right")?];
                let left = self.expr(both[0], depth + 1);
                let outside = self.in_sql;
                self.in_sql = left.is_some_and(|at| self.is_sql(at));
                let both = [left, self.expr(both[1], depth + 1)];
                self.in_sql = outside;
                let adds = field("operator").is_some_and(|own| text(own, self.source) == "+");
                let texts = both
                    .iter()
                    .flatten()
                    .any(|at| matches!(self.step(*at), Some(Step::Text(..) | Step::Sum(..))));
                (adds && (texts || both.iter().all(Option::is_some)))
                    .then(|| self.push(Step::Sum(both.to_vec(), line(node))))
            }
            "selector_expression" => {
                let on = self.expr(field("operand")?, depth + 1)?;
                let name = text(field("field")?, self.source).to_owned();
                Some(self.push(Step::Select(on, name)))
            }
            "call_expression" => self.call(node, depth),
            "index_expression" => {
                let list = self.expr(field("operand")?, depth + 1);
                let index = self.expr(field("index")?, depth + 1);
                Some(self.push(Step::Element(list?, index)))
            }
            "slice_expression" => {
                let all: Vec<_> = items(node);
                let mut all = all.into_iter().map(|own| self.expr(own, depth + 1));
                let list = all.next().flatten();
                all.for_each(drop);
                list
            }
            "type_assertion_expression" => {
                self.expr(field("operand")?, depth + 1);
                Some(self.push(Step::Typed(type_of(field("type")?, self.source))))
            }
            "type_conversion_expression" => self.expr(field("operand")?, depth + 1),
            "composite_literal" => {
                let written = field("type")?;
                let ty = type_of(written, self.source);
                let names = row_names(written, self.source);
                Some(self.make(ty, &names, field("body")?, depth + 1))
            }
            "func_literal" => self.closure(node, depth),
            // `append(all, more(own)...)`.
            "variadic_argument" => self.expr(node.named_child(0)?, depth + 1),
            kind if kind.ends_with("_type") || kind == "type_identifier" => {
                Some(self.push(Step::Typed(type_of(node, self.source))))
            }
            _ => None,
        }
    }

    /// True for a text that is SQL, or a sum that starts with one.
    fn is_sql(&self, mut at: At) -> bool {
        loop {
            match self.step(at) {
                Some(Step::Text(text, _)) => return ikarita_model::sql::is_sql(text),
                Some(Step::Sum(parts, _)) => match parts.first().copied().flatten() {
                    Some(first) => at = first,
                    None => return false,
                },
                _ => return false,
            }
        }
    }

    /// `T{…}`; an element with no type has the type of the list. The rows
    /// of a list of `struct{…}` have these names.
    fn make(&mut self, ty: TypeText, names: &[&str], body: Node<'_>, depth: usize) -> At {
        let element = match &ty {
            TypeText::List(own) => Some((**own).clone()),
            _ => None,
        };
        let mut found = Vec::new();
        for item in items(body) {
            let both = items(item);
            let (name, value) = match (item.kind(), both.as_slice()) {
                ("keyed_element", [key, value]) => (Some(*key), *value),
                (_, [_]) => (None, item),
                _ => continue,
            };
            let name = name.and_then(|name| items(name).first().copied());
            let mut key = String::new();
            if let Some(name) = name {
                if element.is_some() {
                    // The key of a map can be a text or a call.
                    self.visit(name, depth + 1);
                }
                text(name, self.source).clone_into(&mut key);
            }
            let Some(value) = items(value).first().copied() else {
                continue;
            };
            let value = if value.kind() == "literal_value" && depth < DEEPEST {
                let ty = element.clone().unwrap_or_default();
                Some(self.make(ty, &[], value, depth + 1)).inspect(|at| {
                    if let Some(Step::Make(_, own)) = self.steps.get_mut(*at as usize) {
                        for ((key, _), name) in own.iter_mut().zip(names) {
                            if key.is_empty() {
                                (*name).clone_into(key);
                            }
                        }
                    }
                })
            } else {
                self.expr(value, depth + 1)
            };
            found.extend(value.map(|value| (key, value)));
        }
        self.push(Step::Make(ty, found))
    }

    fn closure(&mut self, node: Node<'_>, depth: usize) -> Option<At> {
        let number = u32::try_from(self.closures.len()).ok()?;
        self.closures.push(Closure {
            from: self.next(),
            line: line(node),
            results: results(node, self.source),
            ..Closure::default()
        });
        let outside = std::mem::take(&mut self.gives);
        self.scopes.push(HashMap::new());
        let list = node.child_by_field_name("parameters");
        let parameters = list.map(|list| self.parameters(Some(number), list));
        if let Some(block) = node.child_by_field_name("body") {
            self.visit(block, depth + 1);
        }
        self.scopes.pop();
        let gives = std::mem::replace(&mut self.gives, outside);
        let to = self.next();
        let own = self.closures.get_mut(number as usize)?;
        own.parameters = parameters.unwrap_or_default();
        own.gives = gives;
        own.to = to;
        Some(self.push(Step::Closure(number)))
    }
}

/// True for the kinds that `expr` reads.
pub(super) fn is_expression(kind: &str) -> bool {
    kind.ends_with("_expression")
        || matches!(
            kind,
            "identifier"
                | "composite_literal"
                | "func_literal"
                | "interpreted_string_literal"
                | "raw_string_literal"
        )
}

/// The names of the fields of `[]struct{ path string }`.
fn row_names<'s>(ty: Node<'_>, source: &'s str) -> Vec<&'s str> {
    let row = ty.child_by_field_name("element");
    let Some(row) = row.filter(|row| row.kind() == "struct_type") else {
        return Vec::new();
    };
    let fields = items(row).into_iter().flat_map(items);
    let names = fields.flat_map(|field| field_children(field, "name"));
    names.map(|name| text(name, source)).collect()
}
