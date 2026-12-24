use std::collections::HashMap;

use tree_sitter::Node;

use super::names::Names;
use super::value::{Arg, Base, Chain, Item, Link, Value};
use super::{line_of, text};

mod chain;
mod texts;

/// The room of one value, in levels of its JSON: the reply of the parse
/// child stays under the limit of the JSON reader.
pub(super) const ROOM: usize = 105;
/// The most values of one file.
const VALUES: usize = 200_000;

/// The nodes of the constants and of the properties with a default of the
/// classes of a file.
pub(super) type Members<'t> = HashMap<String, Node<'t>>;

/// The members of the classes at the top of a file: `self::X` is `X`, and
/// `$this->x` is `$x`.
pub(super) fn members<'t>(root: Node<'t>, source: &str) -> Members<'t> {
    let mut found = Members::new();
    let mut spaces = vec![root];
    while let Some(space) = spaces.pop() {
        let mut cursor = space.walk();
        for class in space.named_children(&mut cursor) {
            if matches!(class.kind(), "namespace_definition" | "compound_statement") {
                spaces.push(class);
            }
            let Some(body) = class
                .child_by_field_name("body")
                .filter(|body| body.kind() == "declaration_list")
            else {
                continue;
            };
            let mut inner = body.walk();
            for member in body.named_children(&mut inner) {
                let constant = member.kind() == "const_declaration";
                if !constant && member.kind() != "property_declaration" {
                    continue;
                }
                let mut each = member.walk();
                for element in member.named_children(&mut each) {
                    let value = match element.kind() {
                        "const_element" => element.named_child(1),
                        "property_element" => element.child_by_field_name("default_value"),
                        _ => None,
                    };
                    if let (Some(name), Some(value)) = (element.named_child(0), value) {
                        found.entry(text(name, source).to_owned()).or_insert(value);
                    }
                }
            }
        }
    }
    found
}

/// Gives the value of an expression from its tree.
pub(super) struct Eval<'a, 't> {
    pub source: &'a str,
    pub names: &'a Names,
    pub members: &'a Members<'t>,
    left: usize,
    /// The first byte after an error that closes no block: no value
    /// from there.
    pub limit: usize,
    /// True when a value was too deep or too many.
    pub over: bool,
    /// The first and the last line of each branch and of each loop.
    pub branches: Vec<(u32, u32)>,
}

/// True for code below `parent` that does not always run.
fn is_branch(parent: &str, node: &str) -> bool {
    match node {
        "else_clause" | "else_if_clause" | "foreach_statement" | "for_statement"
        | "while_statement" | "catch_clause" | "case_statement" | "default_statement" => true,
        _ => parent == "if_statement",
    }
}

impl<'a, 't> Eval<'a, 't> {
    pub(super) fn new(source: &'a str, names: &'a Names, members: &'a Members<'t>) -> Self {
        Eval {
            source,
            names,
            members,
            left: VALUES,
            limit: usize::MAX,
            over: false,
            branches: Vec::new(),
        }
    }

    pub(super) fn value(&mut self, node: Node<'_>, room: usize) -> Value {
        if room < 8 || self.left == 0 {
            self.over = true;
            return Value::Other;
        }
        self.left -= 1;
        match node.kind() {
            "string" | "encapsed_string" | "binary_expression" | "name" => self.text(node, room),
            "parenthesized_expression" | "assignment_expression" => {
                let inner = node
                    .child_by_field_name("right")
                    .or_else(|| node.named_child(0));
                inner.map_or(Value::Other, |inner| self.value(inner, room - 1))
            }
            "integer" | "float" => Value::Text(text(node, self.source).to_owned()),
            "array_creation_expression" => self.list(node, room),
            "anonymous_function" => node
                .child_by_field_name("body")
                .map_or(Value::Other, |body| {
                    let mut steps = Vec::new();
                    self.steps(body, room - 2, &mut steps);
                    Value::Closure(steps)
                }),
            "arrow_function" => node
                .child_by_field_name("body")
                .map_or(Value::Other, |body| {
                    Value::Closure(vec![self.value(body, room - 2)])
                }),
            "class_constant_access_expression" | "member_access_expression" => {
                self.member(node, room)
            }
            "function_call_expression" => self
                .base_path(node, room)
                .unwrap_or_else(|| self.chain(node, room)),
            "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression"
            | "object_creation_expression" => self.chain(node, room),
            "require_expression"
            | "require_once_expression"
            | "include_expression"
            | "include_once_expression" => {
                let path = node
                    .named_child(0)
                    .map_or(Value::Other, |path| self.value(path, room - 6));
                Value::Chain(Chain {
                    base: Base::Free,
                    links: vec![Link {
                        name: "require".to_owned(),
                        args: vec![Arg {
                            name: None,
                            value: path,
                        }],
                        line: line_of(node),
                        written: None,
                    }],
                })
            }
            _ => Value::Other,
        }
    }

    /// The values of the statements below a node, also of each branch.
    pub(super) fn steps(&mut self, node: Node<'_>, room: usize, found: &mut Vec<Value>) {
        if room < 8 {
            self.over = true;
            return;
        }
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.start_byte() >= self.limit {
                return;
            }
            if is_branch(node.kind(), child.kind()) {
                let last = child.end_position().row;
                let last = u32::try_from(last).map_or(u32::MAX, |row| row.saturating_add(1));
                self.branches.push((line_of(child), last));
            }
            match child.kind() {
                "expression_statement" | "return_statement" => {
                    if let Some(inner) = child.named_child(0) {
                        found.push(self.value(inner, room));
                    }
                }
                "compound_statement" | "colon_block" | "if_statement" | "else_clause"
                | "else_if_clause" | "foreach_statement" | "for_statement" | "while_statement"
                | "do_statement" | "try_statement" | "catch_clause" | "finally_clause"
                | "switch_statement" | "switch_block" | "case_statement" | "default_statement" => {
                    self.steps(child, room - 1, found);
                }
                _ => {}
            }
        }
    }

    fn list(&mut self, node: Node<'_>, room: usize) -> Value {
        let mut items = Vec::new();
        let mut cursor = node.walk();
        for child in node.named_children(&mut cursor) {
            if child.kind() != "array_element_initializer" {
                continue;
            }
            let last = u32::try_from(child.named_child_count().saturating_sub(1)).unwrap_or(0);
            let Some(value) = child.named_child(last) else {
                continue;
            };
            let key = (last > 0)
                .then(|| child.named_child(0))
                .flatten()
                .map(|key| self.value(key, room - 3).open());
            items.push(Item {
                key,
                value: self.value(value, room - 3),
                line: line_of(child),
            });
        }
        Value::List(items)
    }

    /// `X::class`, `self::NAME`, `$this->name`: the value of a member is the
    /// one that the class of the file declares.
    fn member(&mut self, node: Node<'_>, room: usize) -> Value {
        let name = node.child_by_field_name("name");
        let (Some(of), Some(name)) = (node.named_child(0), name.or_else(|| node.named_child(1)))
        else {
            return Value::Other;
        };
        let (of, name) = (text(of, self.source), text(name, self.source));
        let own = matches!(of, "self" | "static");
        let key = if node.kind() == "member_access_expression" {
            if of != "$this" {
                return Value::Other;
            }
            format!("${name}")
        } else if name.eq_ignore_ascii_case("class") {
            return if own || of.starts_with('$') {
                Value::Other
            } else {
                Value::Class(self.names.class(of))
            };
        } else if let Some(method) = name.strip_prefix("METHOD_") {
            // `Request::METHOD_GET` of Symfony.
            return Value::Text(method.to_owned());
        } else if own {
            name.to_owned()
        } else {
            return Value::Other;
        };
        match self.members.get(&key).copied() {
            // A member that names another member can name itself.
            Some(value) => self.value(value, room / 2),
            None => Value::Other,
        }
    }
}
