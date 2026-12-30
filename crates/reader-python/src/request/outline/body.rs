//! The statements of a function: the names that it binds, and what it runs.

use std::collections::{BTreeMap, BTreeSet};

use tree_sitter::Node;

use super::expr::flag;
use super::given::Given;
use super::guards::both;
use super::{Bind, Class, Ex, Function, Outline, Parameter};
use crate::parse::{children, imported, line_of, node_kind, text};

/// Makes the outline of one file.
pub(super) struct Maker<'s> {
    pub source: &'s str,
    pub found: Outline,
    /// The expressions that can still be read.
    pub left: usize,
    pub over: bool,
    /// The function that the code is in.
    pub at: usize,
    /// The class whose body the code is in.
    pub class: Option<usize>,
    /// The expressions beside the one that is read now.
    pub more: Vec<Ex>,
    /// The line of the statement.
    pub line: u32,
    /// The names with a value that only some callers give.
    pub given: BTreeMap<Given, String>,
    /// The names that got a value before this line.
    pub changed: BTreeSet<Given>,
    /// The names that are true only for a relation that changes.
    pub joins: BTreeSet<Given>,
    /// The names that say if a row is new, or the opposite.
    pub news: BTreeMap<Given, bool>,
}

impl Maker<'_> {
    fn own(&mut self) -> &mut Function {
        &mut self.found.functions[self.at]
    }

    pub(super) fn bind(&mut self, name: &str, bind: Bind) {
        match self.class {
            Some(class) => &mut self.found.classes[class].fields,
            None => &mut self.own().binds,
        }
        .push((name.to_owned(), bind));
    }

    /// An expression that the code runs.
    pub(super) fn run(&mut self, node: Node<'_>) -> Ex {
        self.line = line_of(node);
        let ex = self.ex(node, 0);
        for more in std::mem::take(&mut self.more) {
            self.keep(more);
        }
        ex
    }

    pub(super) fn runs(&mut self, ex: Ex) {
        // A name alone runs nothing.
        if !matches!(ex, Ex::Hole | Ex::Name(_)) {
            self.keep(ex);
        }
    }

    fn keep(&mut self, ex: Ex) {
        let line = self.line;
        let own = self.own();
        own.runs.push(ex);
        own.lines.push(line);
    }

    pub(super) fn block(&mut self, node: Node<'_>) {
        for own in children(node) {
            self.statement(own);
        }
    }

    fn statement(&mut self, node: Node<'_>) {
        match node_kind(node) {
            "import_statement" | "import_from_statement" => {
                for (name, full) in imported(node, self.source) {
                    self.bind(&name, Bind::Import(full));
                }
            }
            "function_definition" => self.function(node, Vec::new()),
            "class_definition" => self.class(node),
            "decorated_definition" => {
                let Some(inner) = node.child_by_field_name("definition") else {
                    return;
                };
                let mut decorators = Vec::new();
                for own in children(node) {
                    if node_kind(own) == "decorator" {
                        let first = children(own).first().copied();
                        decorators.extend(first.map(|own| self.run(own)));
                    }
                }
                if node_kind(inner) == "class_definition" {
                    self.class(inner);
                } else {
                    self.function(inner, decorators);
                }
            }
            "return_statement" => {
                for own in children(node) {
                    let ex = self.run(own);
                    let line = self.line;
                    self.own().gives.push(ex.clone());
                    self.own().given_at.push(line);
                    self.runs(ex);
                }
            }
            "for_statement" => {
                self.each(node);
                for name in ["right", "body", "alternative"] {
                    if let Some(own) = node.child_by_field_name(name) {
                        self.part(own);
                    }
                }
            }
            "with_statement" => {
                for item in with_items(node) {
                    self.with(item);
                }
                if let Some(body) = node.child_by_field_name("body") {
                    self.block(body);
                }
            }
            "expression_statement" => match children(node).as_slice() {
                // A docstring, or a text that stands alone.
                [own] if matches!(node_kind(*own), "string" | "concatenated_string") => {}
                all => {
                    for own in all.iter().copied() {
                        self.part(own);
                    }
                }
            },
            kind => {
                if kind == "if_statement" {
                    self.guards(node);
                }
                let condition = node.child_by_field_name("condition");
                for own in children(node) {
                    if Some(own) == condition {
                        both(own).into_iter().for_each(|own| self.part(own));
                    } else {
                        self.part(own);
                    }
                }
            }
        }
    }

    /// A part of a statement: a block, an assignment or an expression.
    fn part(&mut self, node: Node<'_>) {
        match node_kind(node) {
            "block" => self.block(node),
            "assignment" => self.assignment(node),
            "augmented_assignment" => {
                let left = node.child_by_field_name("left");
                if let Some(left) = left.filter(|own| node_kind(*own) == "attribute") {
                    self.field(left);
                }
                if let Some(right) = node.child_by_field_name("right") {
                    let ex = self.run(right);
                    self.runs(ex);
                }
            }
            kind if kind.ends_with("_clause") || kind.ends_with("_statement") => {
                self.statement(node);
            }
            _ => {
                let ex = self.run(node);
                self.runs(ex);
            }
        }
    }

    fn with(&mut self, item: Node<'_>) {
        let Some(value) = item.child_by_field_name("value") else {
            return;
        };
        let own = children(value);
        if node_kind(value) == "as_pattern"
            && let [value, name, ..] = own.as_slice()
        {
            let ex = self.run(*value);
            self.runs(ex.clone());
            let name = children(*name).first().copied().unwrap_or(*name);
            if node_kind(name) == "identifier" {
                self.bind(text(name, self.source), Bind::With(ex));
            }
            return;
        }
        let ex = self.run(value);
        self.runs(ex.clone());
        // `with lock:` runs code too, and gives no name.
        self.bind("", Bind::With(ex));
    }

    fn function(&mut self, node: Node<'_>, decorators: Vec<Ex>) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let (line, name) = (line_of(name), text(name, self.source));
        let around = self.at;
        let before = match self.class {
            Some(class) => &self.found.classes[class].name,
            None => &self.found.functions[around].name,
        };
        let mut full = if before.is_empty() {
            name.to_owned()
        } else {
            format!("{before}.{name}")
        };
        // A second function with the same name.
        if self.found.functions.iter().any(|own| own.name == full) {
            full = format!("{full} at line {line}");
        }
        let at = self.found.functions.len();
        self.found.functions.push(Function {
            name: full,
            line,
            end: line.max(u32::try_from(node.end_position().row + 1).unwrap_or(u32::MAX)),
            around,
            class: self.class,
            decorators,
            ..Function::default()
        });
        self.bind(name, Bind::Function(at));
        let class = self.class.take();
        self.at = at;
        if let Some(list) = node.child_by_field_name("parameters") {
            self.parameters(list);
        }
        let gives = node.child_by_field_name("return_type");
        self.own().gives_type = gives.map(|own| self.run(own));
        if let Some(body) = node.child_by_field_name("body") {
            self.block(body);
        }
        self.at = around;
        self.class = class;
    }

    fn parameters(&mut self, list: Node<'_>) {
        for own in children(list) {
            let name = match node_kind(own) {
                "identifier" => Some(own),
                "typed_parameter" => children(own).first().copied(),
                _ => own.child_by_field_name("name"),
            };
            let Some(name) = name.filter(|name| node_kind(*name) == "identifier") else {
                continue;
            };
            let of = own.child_by_field_name("type").map(|own| self.run(own));
            let value = own.child_by_field_name("value");
            let flag = value.and_then(flag);
            let is_none = value.is_some_and(|own| node_kind(own) == "none");
            let value = value.map(|own| self.run(own));
            let name = text(name, self.source).to_owned();
            self.own().parameters.push(Parameter {
                name,
                of,
                value,
                flag,
                is_none,
            });
        }
    }

    fn class(&mut self, node: Node<'_>) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let (line, name) = (line_of(name), text(name, self.source));
        let before = match self.class {
            Some(class) => &self.found.classes[class].name,
            None => &self.found.functions[self.at].name,
        };
        let full = if before.is_empty() {
            name.to_owned()
        } else {
            format!("{before}.{name}")
        };
        let mut own = Class {
            name: full,
            line,
            around: self.at,
            ..Class::default()
        };
        for base in node
            .child_by_field_name("superclasses")
            .map_or_else(Vec::new, children)
        {
            if node_kind(base) == "keyword_argument" {
                own.is_table |= text(base, self.source).replace(' ', "") == "table=True";
            } else {
                own.bases.push(self.run(base));
            }
        }
        let at = self.found.classes.len();
        self.found.classes.push(own);
        self.bind(name, Bind::Class(at));
        let class = self.class.replace(at);
        if let Some(body) = node.child_by_field_name("body") {
            self.block(body);
        }
        self.class = class;
    }
}

/// The items of a `with`, also in brackets.
fn with_items(node: Node<'_>) -> Vec<Node<'_>> {
    let clauses = children(node).into_iter();
    let clauses = clauses.filter(|own| node_kind(*own) == "with_clause");
    clauses.flat_map(children).collect()
}
