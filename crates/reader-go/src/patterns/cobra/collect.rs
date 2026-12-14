//! What the pattern `cobra-command` reads in a Go package (05c, "cobra
//! commands", steps 1 to 4): the command literals, where each is bound,
//! the constructors, and the calls `AddCommand`.

use std::collections::HashMap;

use tree_sitter::Node;

use super::literal::{Command, command_of, is_cobra, is_constructor};
use crate::parse::Syntax;
use crate::patterns::node::{
    Step, field_children, items, line, method_call, nodes, text, unparen, walk_skipping,
};

/// What an expression names, before the resolution.
#[derive(Clone, Debug)]
pub(super) enum Ref {
    Command(usize),
    /// A name, in the function with this number, or at package level.
    Name(Option<usize>, String),
    /// A call of the function with this name.
    Call(String),
    Other,
}

/// What a name is bound to.
#[derive(Clone, Debug)]
pub(super) enum Bound {
    Command(usize),
    Call(String),
}

/// One call `AddCommand`: the parent and each child, with the line of
/// each argument.
pub(super) struct Add {
    pub(super) file: usize,
    pub(super) parent: Ref,
    pub(super) children: Vec<(Ref, u32)>,
}

/// The commands of a unit and the steps of their tree.
pub(crate) struct Collected {
    pub commands: Vec<Command>,
    /// Each step from a parent to a child, in the order of the calls.
    pub steps: Vec<(usize, usize)>,
    /// The file and the line of each argument that cannot be resolved.
    pub not_found: Vec<(usize, u32)>,
}

#[derive(Default)]
pub(super) struct Collector {
    pub(super) commands: Vec<Command>,
    /// The command of each literal, by file and the key of its node.
    pub(super) literals: HashMap<(usize, (usize, usize, u16)), usize>,
    pub(super) package: HashMap<String, usize>,
    /// The names of the constructors, and the function number of each.
    pub(super) constructors: HashMap<String, usize>,
    /// The command of each constructor, by function number.
    pub(super) returns: HashMap<usize, Ref>,
    /// True for the number of each constructor.
    pub(super) constructor_numbers: Vec<bool>,
    pub(super) locals: Vec<HashMap<String, Bound>>,
    pub(super) adds: Vec<Add>,
}

/// The commands of a unit, in two sweeps over its files, each with one
/// syntax tree at a time (05a, "The memory of the reader"): first the
/// literals, the package variables and the constructors; then the
/// functions, which need the constructors of each file.
#[derive(Default)]
pub(crate) struct Collect {
    collector: Collector,
    /// The number of the first function of each file.
    starts: Vec<usize>,
    /// The number of functions so far.
    functions: usize,
}

impl Collect {
    /// The first sweep: one file, the file at this index of the unit.
    pub(crate) fn first(&mut self, file: usize, syntax: &Syntax) {
        while self.starts.len() <= file {
            self.starts.push(self.functions);
        }
        let collector = &mut self.collector;
        let names = syntax.names(is_cobra);
        let text_of = syntax.source.as_str();
        let root = syntax.tree.root_node();
        for node in nodes(root) {
            if let Some(command) = command_of(node, text_of, &names, file) {
                collector
                    .literals
                    .insert((file, key(node)), collector.commands.len());
                collector.commands.push(command);
            }
        }
        for declaration in items(root) {
            match declaration.kind() {
                "var_declaration" => collector.package_vars(declaration, text_of, file),
                "function_declaration" | "method_declaration" => {
                    let number = self.functions;
                    self.functions += 1;
                    let constructor = declaration.kind() == "function_declaration"
                        && is_constructor(declaration, text_of, &names);
                    if let (true, Some(name)) =
                        (constructor, declaration.child_by_field_name("name"))
                    {
                        collector
                            .constructors
                            .entry(text(name, text_of).to_owned())
                            .or_insert(number);
                    }
                }
                _ => {}
            }
        }
    }

    /// Between the sweeps: the functions and the constructors are known.
    pub(crate) fn between(&mut self) {
        let collector = &mut self.collector;
        collector.locals = vec![HashMap::new(); self.functions];
        collector.constructor_numbers = vec![false; self.functions];
        for number in collector.constructors.values() {
            if let Some(flag) = collector.constructor_numbers.get_mut(*number) {
                *flag = true;
            }
        }
    }

    /// The second sweep: the functions of one file.
    pub(crate) fn second(&mut self, file: usize, syntax: &Syntax) {
        let Some(&start) = self.starts.get(file) else {
            return;
        };
        let text_of = syntax.source.as_str();
        let declarations = items(syntax.tree.root_node())
            .into_iter()
            .filter(|node| matches!(node.kind(), "function_declaration" | "method_declaration"));
        for (number, declaration) in (start..).zip(declarations) {
            self.collector.function(file, number, declaration, text_of);
        }
    }

    /// The commands and the steps of their tree.
    pub(crate) fn resolve(self) -> Collected {
        self.collector.resolve_all()
    }
}

/// The key of a node that stays the same when its file is parsed again:
/// its bytes and its kind.
fn key(node: Node<'_>) -> (usize, usize, u16) {
    (node.start_byte(), node.end_byte(), node.kind_id())
}

impl Collector {
    fn literal(&self, node: Node<'_>, file: usize) -> Option<usize> {
        let mut node = unparen(node);
        if node.kind() == "unary_expression" {
            node = unparen(node.child_by_field_name("operand")?);
        }
        self.literals.get(&(file, key(node))).copied()
    }

    fn package_vars(&mut self, declaration: Node<'_>, source: &str, file: usize) {
        let mut specs = Vec::new();
        for child in items(declaration) {
            match child.kind() {
                "var_spec" => specs.push(child),
                "var_spec_list" => specs.extend(items(child)),
                _ => {}
            }
        }
        for spec in specs {
            let Some(values) = spec.child_by_field_name("value") else {
                continue;
            };
            for (name, value) in field_children(spec, "name").into_iter().zip(items(values)) {
                if let Some(command) = self.literal(value, file) {
                    self.package
                        .entry(text(name, source).to_owned())
                        .or_insert(command);
                }
            }
        }
    }

    /// What an expression names in the function with this number.
    fn reference(&self, node: Node<'_>, source: &str, file: usize, function: Option<usize>) -> Ref {
        if let Some(command) = self.literal(node, file) {
            return Ref::Command(command);
        }
        let mut node = unparen(node);
        if node.kind() == "unary_expression"
            && node
                .child_by_field_name("operator")
                .is_some_and(|operator| text(operator, source) == "&")
            && let Some(operand) = node.child_by_field_name("operand")
        {
            node = unparen(operand);
        }
        match node.kind() {
            "identifier" => Ref::Name(function, text(node, source).to_owned()),
            "call_expression" => match node.child_by_field_name("function").map(unparen) {
                Some(called) if called.kind() == "identifier" => {
                    Ref::Call(text(called, source).to_owned())
                }
                _ => Ref::Other,
            },
            _ => Ref::Other,
        }
    }

    /// The bindings, the calls `AddCommand` and the command of a
    /// constructor, in one function with the function literals in it.
    fn function(&mut self, file: usize, number: usize, function: Node<'_>, source: &str) {
        let list = nodes(function);
        for node in &list {
            self.bind(*node, source, file, number);
        }
        if self
            .constructor_numbers
            .get(number)
            .copied()
            .unwrap_or(false)
        {
            let mut first_return: Option<Node<'_>> = None;
            walk_skipping(function, &|node| node.kind() == "func_literal", |step| {
                if let Step::Enter(node) = step
                    && node.kind() == "return_statement"
                    && first_return.is_none()
                {
                    let value = node.named_child(0).map(items).unwrap_or_default();
                    if let [one] = value.as_slice()
                        && self.is_command_value(*one, source, file, number)
                    {
                        first_return = Some(*one);
                    }
                }
            });
            if let Some(value) = first_return {
                let reference = self.reference(value, source, file, Some(number));
                self.returns.insert(number, reference);
            }
        }
        for node in list {
            self.add(node, source, file, number);
        }
    }

    /// True when the value is a command literal, or a local name bound to
    /// one (the return of a constructor).
    fn is_command_value(&self, value: Node<'_>, source: &str, file: usize, number: usize) -> bool {
        if self.literal(value, file).is_some() {
            return true;
        }
        let value = unparen(value);
        value.kind() == "identifier"
            && self.locals.get(number).is_some_and(|locals| {
                matches!(locals.get(text(value, source)), Some(Bound::Command(_)))
            })
    }

    fn bind(&mut self, node: Node<'_>, source: &str, file: usize, number: usize) {
        let pairs: Vec<(Node<'_>, Node<'_>)> = match node.kind() {
            "short_var_declaration" | "assignment_statement" => {
                let plain = node
                    .child_by_field_name("operator")
                    .is_none_or(|operator| text(operator, source) == "=");
                match (
                    node.child_by_field_name("left"),
                    node.child_by_field_name("right"),
                ) {
                    (Some(left), Some(right)) if plain => {
                        items(left).into_iter().zip(items(right)).collect()
                    }
                    _ => Vec::new(),
                }
            }
            "var_spec" => match node.child_by_field_name("value") {
                Some(values) => field_children(node, "name")
                    .into_iter()
                    .zip(items(values))
                    .collect(),
                None => Vec::new(),
            },
            _ => Vec::new(),
        };
        for (name, value) in pairs {
            if name.kind() != "identifier" {
                continue;
            }
            let bound = match self.reference(value, source, file, Some(number)) {
                Ref::Command(command) => Bound::Command(command),
                Ref::Call(called) if self.constructors.contains_key(&called) => Bound::Call(called),
                _ => continue,
            };
            if let Some(locals) = self.locals.get_mut(number) {
                locals.entry(text(name, source).to_owned()).or_insert(bound);
            }
        }
    }

    fn add(&mut self, node: Node<'_>, source: &str, file: usize, number: usize) {
        let Some((method, operand, arguments)) = method_call(node, source) else {
            return;
        };
        if method != "AddCommand" {
            return;
        }
        let parent = self.reference(operand, source, file, Some(number));
        let children = arguments
            .into_iter()
            .map(|argument| {
                let reference = if argument.kind() == "variadic_argument" {
                    Ref::Other
                } else {
                    self.reference(argument, source, file, Some(number))
                };
                (reference, line(argument))
            })
            .collect();
        self.adds.push(Add {
            file,
            parent,
            children,
        });
    }
}
