//! The steps of a function body: its variables, its statements and its
//! expressions.

use std::collections::HashMap;

use tree_sitter::Node;

use super::expr::is_expression;
use super::types::{parameters, type_of};
use super::{At, Closure, Step, TypeText};
use crate::patterns::{field_children, items, text};

/// The deepest code that the outline follows. The largest depth of the
/// apps that were measured is below 100.
pub(super) const DEEPEST: usize = 400;

/// The steps of one function while the walk is in it.
pub(super) struct Body<'s> {
    pub(super) source: &'s str,
    pub(super) steps: Vec<Step>,
    /// The most steps.
    most: usize,
    pub(super) closures: Vec<Closure>,
    /// The variables of each open block.
    pub(super) scopes: Vec<HashMap<&'s str, At>>,
    /// The values of the first result of the innermost function.
    pub(super) gives: Vec<At>,
    pub(super) over: bool,
    /// True in a sum that starts with SQL: each text of it counts.
    pub(super) in_sql: bool,
}

impl<'s> Body<'s> {
    pub(super) fn new(source: &'s str, most: usize) -> Self {
        Body {
            source,
            steps: Vec::new(),
            most,
            closures: Vec::new(),
            scopes: vec![HashMap::new()],
            gives: Vec::new(),
            over: false,
            in_sql: false,
        }
    }

    pub(super) fn parts(&mut self) -> (Vec<Step>, Vec<Closure>) {
        (
            std::mem::take(&mut self.steps),
            std::mem::take(&mut self.closures),
        )
    }

    pub(super) fn push(&mut self, step: Step) -> At {
        if self.steps.len() >= self.most {
            self.over = true;
            return 0;
        }
        self.steps.push(step);
        self.next() - 1
    }

    pub(super) fn next(&self) -> At {
        At::try_from(self.steps.len()).unwrap_or(At::MAX)
    }

    pub(super) fn step(&self, at: At) -> Option<&Step> {
        self.steps.get(at as usize)
    }

    /// A new variable of the innermost block.
    fn declare(&mut self, name: &'s str, values: Vec<At>) -> At {
        let at = self.push(Step::Variable(values));
        self.name(name, at);
        at
    }

    fn name(&mut self, name: &'s str, at: At) {
        if let Some(scope) = self.scopes.last_mut()
            && name != "_"
            && !name.is_empty()
        {
            scope.insert(name, at);
        }
    }

    /// The variable of the function with this name.
    pub(super) fn variable(&self, name: &str) -> Option<At> {
        self.scopes
            .iter()
            .rev()
            .find_map(|own| own.get(name))
            .copied()
    }

    pub(super) fn declare_typed(&mut self, name: &'s str, ty: TypeText) -> At {
        let typed = self.push(Step::Typed(ty));
        let at = self.push(Step::Variable(vec![typed]));
        self.name(name, at);
        at
    }

    /// The parameters of a function or of a closure.
    pub(super) fn parameters(&mut self, closure: Option<u32>, list: Node<'_>) -> Vec<TypeText> {
        let found = parameters(list, self.source);
        for (number, (name, ty)) in (0..).zip(&found) {
            let own = self.push(Step::Parameter(closure, number, ty.clone()));
            let at = self.push(Step::Variable(vec![own]));
            self.name(name, at);
        }
        found.into_iter().map(|(_, ty)| ty).collect()
    }

    /// The variables of a declaration of the package.
    pub(super) fn globals(&mut self, node: Node<'_>, found: &mut Vec<(String, At)>) {
        for spec in items(node) {
            if spec.kind() == "var_spec_list" {
                self.globals(spec, found);
                continue;
            }
            let names = field_children(spec, "name");
            let values = self.values(spec, names.len());
            for (name, value) in names.iter().zip(values) {
                if let Some(value) = value {
                    found.push((text(*name, self.source).to_owned(), value));
                }
            }
        }
    }

    /// The values of a `var` or a `const` line: the written type first.
    fn values(&mut self, spec: Node<'_>, names: usize) -> Vec<Option<At>> {
        let typed = spec.child_by_field_name("type");
        let typed = typed.map(|ty| self.push(Step::Typed(type_of(ty, self.source))));
        let mut values = match spec.child_by_field_name("value") {
            Some(list) => self.each(&items(list), names, 0),
            None => vec![None; names],
        };
        if let Some(typed) = typed {
            for value in &mut values {
                let all = [Some(typed), *value].into_iter().flatten().collect();
                *value = Some(self.push(Step::Variable(all)));
            }
        }
        values
    }

    /// The value for each name on the left of a `=`.
    fn each(&mut self, right: &[Node<'_>], names: usize, depth: usize) -> Vec<Option<At>> {
        if let [one] = right
            && names > 1
        {
            let value = self.expr(*one, depth);
            let is_call = value.is_some_and(|at| matches!(self.step(at), Some(Step::Call(_))));
            return (0..names)
                .map(|number| match value {
                    Some(at) if is_call => {
                        let number = u32::try_from(number).unwrap_or(u32::MAX);
                        Some(self.push(Step::Result(at, number)))
                    }
                    // `v, ok := x.(T)`.
                    _ => value.filter(|_| number == 0),
                })
                .collect();
        }
        right.iter().map(|own| self.expr(*own, depth)).collect()
    }

    /// A statement, or a node with statements inside it.
    pub(super) fn visit(&mut self, node: Node<'_>, depth: usize) {
        if depth > DEEPEST {
            self.over = true;
            return;
        }
        match node.kind() {
            "block"
            | "if_statement"
            | "for_statement"
            | "expression_switch_statement"
            | "type_switch_statement"
            | "select_statement"
            | "expression_case"
            | "default_case"
            | "communication_case" => {
                self.scopes.push(HashMap::new());
                if node.kind() == "type_switch_statement" {
                    self.type_switch(node, depth);
                } else {
                    self.inside(node, depth);
                }
                self.scopes.pop();
            }
            "short_var_declaration" | "assignment_statement" | "receive_statement" => {
                self.assign(node, depth)
            }
            "range_clause" => {
                let right = node.child_by_field_name("right");
                let list = right.and_then(|right| self.expr(right, depth + 1));
                let left = node
                    .child_by_field_name("left")
                    .map(items)
                    .unwrap_or_default();
                for (number, target) in left.into_iter().enumerate() {
                    let value = list.filter(|_| number == 1);
                    let value = value.map(|list| self.push(Step::Element(list, None)));
                    self.set(target, value, true, depth);
                }
            }
            "var_spec" | "const_spec" => {
                let names = field_children(node, "name");
                let values = self.values(node, names.len());
                for (name, value) in names.iter().zip(values) {
                    let name = text(*name, self.source);
                    self.declare(name, value.into_iter().collect());
                }
            }
            "return_statement" => {
                let values = items(node).into_iter().flat_map(items);
                let values: Vec<_> = values.collect();
                for (number, value) in values.into_iter().enumerate() {
                    let value = self.expr(value, depth + 1);
                    if number == 0 {
                        self.gives.extend(value);
                    }
                }
            }
            "comment" | "type_declaration" | "label_name" => {}
            kind if is_expression(kind) => {
                self.expr(node, depth + 1);
            }
            _ => self.inside(node, depth),
        }
    }

    fn inside(&mut self, node: Node<'_>, depth: usize) {
        for child in items(node) {
            self.visit(child, depth + 1);
        }
    }

    /// `switch v := x.(type)`: `v` has the type of each case.
    fn type_switch(&mut self, node: Node<'_>, depth: usize) {
        let alias = node
            .child_by_field_name("alias")
            .map(items)
            .unwrap_or_default();
        let value = node.child_by_field_name("value");
        let value = value.and_then(|value| self.expr(value, depth + 1));
        for case in items(node) {
            if !matches!(case.kind(), "type_case" | "default_case") {
                continue;
            }
            self.scopes.push(HashMap::new());
            let types = field_children(case, "type");
            if let Some(name) = alias.first() {
                let own = match types.as_slice() {
                    [one] => Some(self.push(Step::Typed(type_of(*one, self.source)))),
                    _ => value,
                };
                self.declare(text(*name, self.source), own.into_iter().collect());
            }
            for child in items(case) {
                if !types.iter().any(|ty| ty.id() == child.id()) {
                    self.visit(child, depth + 1);
                }
            }
            self.scopes.pop();
        }
    }

    fn assign(&mut self, node: Node<'_>, depth: usize) {
        let left = node
            .child_by_field_name("left")
            .map(items)
            .unwrap_or_default();
        let right = node
            .child_by_field_name("right")
            .map(items)
            .unwrap_or_default();
        let declares = node.kind() != "assignment_statement";
        let operator = node.child_by_field_name("operator");
        let adds = operator.is_some_and(|own| text(own, self.source) != "=");
        let values = self.each(&right, left.len(), depth + 1);
        for (target, value) in left.into_iter().zip(values) {
            // `query += " ORDER BY id"` keeps the value of the variable.
            self.set(target, value.filter(|_| !adds), declares, depth);
        }
    }

    fn set(&mut self, target: Node<'_>, value: Option<At>, declares: bool, depth: usize) {
        if target.kind() == "identifier" {
            let name = text(target, self.source);
            let known = if declares {
                self.scopes.last().and_then(|own| own.get(name)).copied()
            } else {
                self.variable(name)
            };
            match known {
                Some(at) => {
                    if let (Some(value), Some(Step::Variable(own))) =
                        (value, self.steps.get_mut(at as usize))
                        && !own.contains(&value)
                    {
                        own.push(value);
                    }
                }
                None if declares => {
                    self.declare(name, value.into_iter().collect());
                }
                None => {
                    if let Some(value) = value {
                        let own = self.push(Step::Name(name.to_owned()));
                        self.push(Step::Set(own, value));
                    }
                }
            }
            return;
        }
        if let (Some(own), Some(value)) = (self.expr(target, depth + 1), value)
            && matches!(self.step(own), Some(Step::Select(..)))
        {
            self.push(Step::Set(own, value));
        }
    }
}
