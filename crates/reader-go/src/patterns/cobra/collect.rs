//! What the pattern `cobra-command` reads in a Go package (05c, "cobra
//! commands", steps 1 to 4): the command literals, where each is bound,
//! the constructors, and the calls `AddCommand`.

use std::collections::HashMap;

use tree_sitter::Node;

use crate::patterns::GoUnit;
use crate::patterns::node::{
    Step, field_children, is_library, is_qualified, items, line, nodes, string_literal, text,
    unparen, walk_skipping,
};

fn is_cobra(path: &str) -> bool {
    is_library(path, "github.com/spf13/cobra")
}

/// One command literal.
#[derive(Clone, Debug)]
pub(crate) struct Command {
    pub file: usize,
    /// The name from `Use`, up to the first space; `None` for no name.
    pub name: Option<String>,
    /// The line of the field `Use`, or of the literal when it has none.
    pub line: u32,
    /// The line of the literal.
    pub literal_line: u32,
    /// The literal has a field `Run` or `RunE`.
    pub runs: bool,
}

/// What an expression names, before the resolution.
#[derive(Clone, Debug)]
enum Ref {
    Command(usize),
    /// A name, in the function with this number, or at package level.
    Name(Option<usize>, String),
    /// A call of the function with this name.
    Call(String),
    Other,
}

/// What a name is bound to.
#[derive(Clone, Debug)]
enum Bound {
    Command(usize),
    Call(String),
}

/// One call `AddCommand`: the parent and each child, with the line of
/// each argument.
struct Add {
    file: usize,
    parent: Ref,
    children: Vec<(Ref, u32)>,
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
struct Collector {
    commands: Vec<Command>,
    /// The command of each literal, by file and node.
    literals: HashMap<(usize, usize), usize>,
    package: HashMap<String, usize>,
    /// The names of the constructors, and the function number of each.
    constructors: HashMap<String, usize>,
    /// The command of each constructor, by function number.
    returns: HashMap<usize, Ref>,
    /// True for the number of each constructor.
    constructor_numbers: Vec<bool>,
    locals: Vec<HashMap<String, Bound>>,
    adds: Vec<Add>,
}

pub(crate) fn collect(unit: &GoUnit) -> Collected {
    let mut collector = Collector::default();
    let mut functions = Vec::new();
    for (file, source) in unit.files.iter().enumerate() {
        let names = source.names(is_cobra);
        let text_of = source.syntax.source.as_str();
        let root = source.syntax.tree.root_node();
        for node in nodes(root) {
            if let Some(command) = command_of(node, text_of, &names, file) {
                collector
                    .literals
                    .insert((file, node.id()), collector.commands.len());
                collector.commands.push(command);
            }
        }
        for declaration in items(root) {
            match declaration.kind() {
                "var_declaration" => collector.package_vars(declaration, text_of, file),
                "function_declaration" | "method_declaration" => {
                    let number = functions.len();
                    functions.push((file, declaration));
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
    collector.locals = vec![HashMap::new(); functions.len()];
    collector.constructor_numbers = vec![false; functions.len()];
    for number in collector.constructors.values() {
        if let Some(flag) = collector.constructor_numbers.get_mut(*number) {
            *flag = true;
        }
    }
    for (number, (file, declaration)) in functions.iter().enumerate() {
        let source = unit.files[*file].syntax.source.as_str();
        collector.function(*file, number, *declaration, source);
    }
    collector.resolve_all()
}

/// The command of a composite literal of the type `cobra.Command`.
fn command_of(node: Node<'_>, source: &str, names: &[String], file: usize) -> Option<Command> {
    if node.kind() != "composite_literal" {
        return None;
    }
    let ty = node.child_by_field_name("type")?;
    if !is_qualified(ty, source, names, &["Command"]) {
        return None;
    }
    let mut command = Command {
        file,
        name: None,
        line: line(node),
        literal_line: line(node),
        runs: false,
    };
    let body = node.child_by_field_name("body")?;
    for element in items(body) {
        if element.kind() != "keyed_element" {
            continue;
        }
        let key = element
            .child_by_field_name("key")
            .and_then(|key| key.named_child(0));
        let key = key.map_or("", |key| text(key, source));
        let value = element
            .child_by_field_name("value")
            .and_then(|value| value.named_child(0));
        match key {
            "Use" => {
                command.line = line(element);
                command.name = value
                    .and_then(|value| string_literal(value, source))
                    .map(|value| value.split(' ').next().unwrap_or("").to_owned())
                    .filter(|name| !name.is_empty());
            }
            "Run" | "RunE" => command.runs = true,
            _ => {}
        }
    }
    Some(command)
}

/// True for a function with no receiver and the one result
/// `*cobra.Command`.
fn is_constructor(function: Node<'_>, source: &str, names: &[String]) -> bool {
    let Some(result) = function.child_by_field_name("result") else {
        return false;
    };
    let ty = if result.kind() == "parameter_list" {
        let list = items(result);
        match list.as_slice() {
            [one]
                if one.kind() == "parameter_declaration"
                    && field_children(*one, "name").len() <= 1 =>
            {
                one.child_by_field_name("type")
            }
            _ => None,
        }
    } else {
        Some(result)
    };
    ty.filter(|ty| ty.kind() == "pointer_type")
        .and_then(|ty| ty.named_child(0))
        .is_some_and(|inner| is_qualified(inner, source, names, &["Command"]))
}

impl Collector {
    fn literal(&self, node: Node<'_>, file: usize) -> Option<usize> {
        let mut node = unparen(node);
        if node.kind() == "unary_expression" {
            node = unparen(node.child_by_field_name("operand")?);
        }
        self.literals.get(&(file, node.id())).copied()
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
        let Some((method, operand, arguments)) = crate::patterns::node::method_call(node, source)
        else {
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

    /// The command that a reference names. A constructor resolves to the
    /// command of its first return; the walk through names stops after as
    /// many steps as there are functions, so that no loop can run on.
    fn resolve(&self, reference: &Ref) -> Option<usize> {
        let mut at = reference.clone();
        for _ in 0..=self.locals.len() + 1 {
            at = match at {
                Ref::Command(command) => return Some(command),
                Ref::Other => return None,
                Ref::Name(function, name) => {
                    let local = function.and_then(|number| self.locals.get(number)?.get(&name));
                    match local {
                        Some(Bound::Command(command)) => return Some(*command),
                        Some(Bound::Call(called)) => Ref::Call(called.clone()),
                        None => return self.package.get(&name).copied(),
                    }
                }
                Ref::Call(called) => {
                    let number = self.constructors.get(&called)?;
                    self.returns.get(number)?.clone()
                }
            };
        }
        None
    }

    fn resolve_all(self) -> Collected {
        let mut steps = Vec::new();
        let mut not_found = Vec::new();
        for add in &self.adds {
            let parent = self.resolve(&add.parent);
            for (child, line) in &add.children {
                match (parent, self.resolve(child)) {
                    (Some(parent), Some(child)) => steps.push((parent, child)),
                    _ => not_found.push((add.file, *line)),
                }
            }
        }
        Collected {
            commands: self.commands,
            steps,
            not_found,
        }
    }
}
