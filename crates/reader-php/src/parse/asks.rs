//! What each method does with its objects, in the order of the code: the calls, the relations and the rows, so that the map knows which tables an address reads and writes (35a).

pub(crate) use joins::Join;
use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::inside::{Inside, property, type_of};
use super::members::Seen;
use super::{line_of, text};
use closures::{Outside, is_closure};
use joins::Part;

mod closures;
mod joins;
mod words;

pub(super) use words::table;

/// One value that a method uses. A number is the place of an earlier value
/// of the same method.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Ask {
    /// `$this`.
    #[serde(rename = "t")]
    This,
    /// An object of a class: a parameter, `new X`, `app(X::class)`.
    #[serde(rename = "o")]
    Object(String),
    /// The class itself: `X::all()`; no text for `self` and `static`.
    #[serde(rename = "s")]
    Scope(String),
    /// A property as the code writes it.
    #[serde(rename = "p")]
    Property(u32, String, u32),
    /// A call of a method, in lowercase, with the fixed words of its
    /// arguments, its line, and the value of its first argument.
    #[serde(rename = "c")]
    Call(u32, String, Vec<String>, u32, Option<u32>),
    /// A call of a function, by the names that PHP tries.
    #[serde(rename = "f")]
    Function(Vec<String>, Vec<String>, u32),
    /// One row of a list: `foreach`, or the parameter of `each`.
    #[serde(rename = "r")]
    Row(u32),
    /// The query that a closure gets.
    #[serde(rename = "q")]
    Query(u32),
    /// A table that a call joins to a query.
    #[serde(rename = "j")]
    Join(Join),
    /// The query of a relation that a closure gets: `Lines` of a query.
    #[serde(rename = "l")]
    Related(u32, String),
}

/// The state inside one method.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Room {
    vars: HashMap<String, Var>,
    /// The values by node, and the properties by their name.
    nodes: HashMap<usize, Option<u32>>,
    named: HashMap<(u32, String), u32>,
    /// The texts and the lists that the code gives to each variable.
    parts: HashMap<String, Vec<Part>>,
    /// The value that a call gives to a closure, and what is outside the
    /// open closures.
    given: HashMap<usize, u32>,
    outside: Vec<Outside>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Var {
    Class(String),
    At(u32),
}

/// The most links of one chain, and the most values of one method.
const DEPTH: usize = 64;
const VALUES: usize = 4_000;

/// Takes the values of one node; the nodes come before the nodes inside
/// them.
pub(super) fn take(
    kind: &str,
    node: Node<'_>,
    seen: &Seen<'_, '_>,
    member: usize,
    inside: &mut Inside,
) {
    let field = |name: &str| node.child_by_field_name(name);
    inside.room.close(node);
    match kind {
        "anonymous_function" | "arrow_function" => inside.room.open(node, seen.source),
        "simple_parameter" | "property_promotion_parameter" => {
            let class = field("type").and_then(|node| type_of(node, seen));
            if let (Some(name), Some(class)) = (field("name"), class) {
                let name = property(text(name, seen.source));
                // A closure of a query names only `Builder`.
                let is_query = is_builder(&class) || class.starts_with("Cake\\ORM\\Query");
                let known = inside.room.vars.contains_key(&name) && is_query;
                if !known {
                    inside.room.vars.insert(name, Var::Class(class));
                }
            }
        }
        "assignment_expression" => {
            let (Some(left), Some(right)) = (field("left"), field("right")) else {
                return;
            };
            let mut asks = Asks::new(seen, member, inside);
            let value = asks.value(right, 0);
            asks.keep_part(left, right);
            if left.kind() == "variable_name" {
                let name = property(text(left, seen.source));
                match value {
                    Some(at) => inside.room.vars.insert(name, Var::At(at)),
                    None => inside.room.vars.remove(&name),
                };
            } else if let (Some(at), Some(name)) = (value, own_property(left, seen.source)) {
                inside.members[member].sets.push((name.to_owned(), at));
            }
        }
        "augmented_assignment_expression" => {
            if let (Some(left), Some(right)) = (field("left"), field("right")) {
                Asks::new(seen, member, inside).keep_part(left, right);
            }
        }
        "foreach_statement" => {
            Asks::new(seen, member, inside).rows(node);
        }
        "return_statement" => {
            let mut above = seen.above.iter().rev();
            let closure = above
                .by_ref()
                .take_while(|node| node.kind() != "method_declaration")
                .any(|node| is_closure(*node));
            if !closure
                && let Some(value) = node.named_child(0)
                && let Some(at) = Asks::new(seen, member, inside).value(value, 0)
            {
                inside.members[member].gives.push(at);
            }
        }
        "member_access_expression"
        | "nullsafe_member_access_expression"
        | "member_call_expression"
        | "nullsafe_member_call_expression"
        | "scoped_call_expression"
        | "function_call_expression"
        | "object_creation_expression" => {
            Asks::new(seen, member, inside).value(node, 0);
        }
        _ => {}
    }
}

pub(crate) fn is_builder(class: &str) -> bool {
    class.ends_with("\\Builder") || class.contains("\\Eloquent\\Relations\\")
}

fn first(call: Node<'_>) -> Option<Node<'_>> {
    let list = call.child_by_field_name("arguments")?;
    list.named_child(0)?.named_child(0)
}

/// The name of `$this->name`.
fn own_property<'s>(node: Node<'_>, source: &'s str) -> Option<&'s str> {
    let object = node.child_by_field_name("object")?;
    (text(object, source) == "$this")
        .then(|| node.child_by_field_name("name"))
        .flatten()
        .map(|name| text(name, source))
}

struct Asks<'a, 's, 't> {
    seen: &'a Seen<'s, 't>,
    member: usize,
    inside: &'a mut Inside,
}

impl<'a, 's, 't> Asks<'a, 's, 't> {
    fn new(seen: &'a Seen<'s, 't>, member: usize, inside: &'a mut Inside) -> Self {
        Asks {
            seen,
            member,
            inside,
        }
    }

    fn push(&mut self, ask: Ask) -> Option<u32> {
        let asks = &mut self.inside.members[self.member].asks;
        if asks.len() >= VALUES {
            return None;
        }
        asks.push(ask);
        u32::try_from(asks.len() - 1).ok()
    }

    fn this(&mut self) -> Option<u32> {
        self.once((u32::MAX, String::new()), || Ask::This)
    }

    /// A value that a method makes one time.
    fn once(&mut self, key: (u32, String), ask: impl Fn() -> Ask) -> Option<u32> {
        if let Some(at) = self.inside.room.named.get(&key) {
            return Some(*at);
        }
        let at = self.push(ask())?;
        self.inside.room.named.insert(key, at);
        Some(at)
    }

    /// The place of the value of an expression, when the code says what it
    /// is.
    fn value(&mut self, node: Node<'_>, depth: usize) -> Option<u32> {
        if depth > DEPTH {
            return None;
        }
        if let Some(known) = self.inside.room.nodes.get(&node.id()) {
            return *known;
        }
        let kind = node.kind();
        let at = self.fresh(kind, node, depth);
        if kind.ends_with("_expression") {
            self.inside.room.nodes.insert(node.id(), at);
        }
        at
    }

    fn fresh(&mut self, kind: &str, node: Node<'_>, depth: usize) -> Option<u32> {
        let source = self.seen.source;
        let field = |name: &str| node.child_by_field_name(name);
        match kind {
            "variable_name" => {
                let name = property(text(node, source));
                if name == "this" {
                    return self.this();
                }
                match self.inside.room.vars.get(&name)?.clone() {
                    Var::At(at) => Some(at),
                    Var::Class(class) => {
                        let at = self.push(Ask::Object(class))?;
                        self.inside.room.vars.insert(name, Var::At(at));
                        Some(at)
                    }
                }
            }
            "parenthesized_expression" | "clone_expression" => {
                self.value(node.named_child(0)?, depth + 1)
            }
            "assignment_expression" => self.value(field("right")?, depth + 1),
            "conditional_expression" => {
                let body = field("body").and_then(|body| self.value(body, depth + 1));
                body.or_else(|| self.value(field("alternative")?, depth + 1))
            }
            "binary_expression" if text(field("operator")?, source) == "??" => {
                let left = self.value(field("left")?, depth + 1);
                left.or_else(|| self.value(field("right")?, depth + 1))
            }
            "match_expression" => {
                let body = field("body")?;
                let mut cursor = body.walk();
                let mut arms = body.named_children(&mut cursor);
                arms.find_map(|arm| {
                    self.value(arm.child_by_field_name("return_expression")?, depth + 1)
                })
            }
            "object_creation_expression" => {
                let class = self.class(node.named_child(0)?)?;
                let at = self.push(Ask::Object(class))?;
                self.push(Ask::Call(
                    at,
                    "__construct".to_owned(),
                    Vec::new(),
                    line_of(node),
                    None,
                ));
                Some(at)
            }
            "member_access_expression" | "nullsafe_member_access_expression" => {
                let name = field("name").filter(|name| name.kind() == "name")?;
                let name = text(name, source);
                let of = self.value(field("object")?, depth + 1)?;
                let line = line_of(node);
                self.once((of, name.to_owned()), || {
                    Ask::Property(of, name.to_owned(), line)
                })
            }
            "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression" => {
                let of = match field("scope") {
                    Some(scope) => match text(scope, source) {
                        "parent" => self.this(),
                        "self" | "static" => {
                            self.once((u32::MAX - 1, String::new()), || Ask::Scope(String::new()))
                        }
                        _ => {
                            let class = self.class(scope)?;
                            self.push(Ask::Scope(class))
                        }
                    },
                    None => self.value(field("object")?, depth + 1),
                };
                let name = field("name").filter(|name| name.kind() == "name")?;
                let method = text(name, source).to_ascii_lowercase();
                self.joins(&method, node, of);
                let of = of?;
                self.closures(node, of, &method);
                // `$this->paginate($this->Orders)`, `$this->visible($query)`.
                let given = first(node)
                    .filter(|value| {
                        value.kind() == "variable_name" || value.kind().contains("member_")
                    })
                    .and_then(|value| self.value(value, depth + 1));
                let words = self.words_of(&method, node);
                let find = method == "find";
                let at = self.push(Ask::Call(of, method, words, line_of(name), given))?;
                if find {
                    self.joins_of_options(node, at);
                }
                self.returned(node).or(Some(at))
            }
            "function_call_expression" => {
                let function = field("function").filter(|name| name.kind().ends_with("name"))?;
                let names = self.seen.names.function(text(function, source));
                let words = self.words_of(names.last()?, node);
                self.push(Ask::Function(names, words, line_of(node)))
            }
            _ => None,
        }
    }

    fn class(&self, node: Node<'_>) -> Option<String> {
        let written = text(node, self.seen.source);
        let own = ["self", "static", "parent"];
        (node.kind().ends_with("name")
            && !own.iter().any(|word| written.eq_ignore_ascii_case(word)))
        .then(|| self.seen.names.class(written))
    }
}

#[cfg(test)]
mod tests;
