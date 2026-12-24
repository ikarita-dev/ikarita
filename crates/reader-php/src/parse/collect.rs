use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use super::text;

/// What the second walk keeps of one file, for its addresses and for the
/// paths that it reads (31f). Only a file whose text can hold one of them is
/// walked again.
#[derive(Default)]
pub(super) struct Collector<'t> {
    /// Each string, with true for one that another text follows.
    pub strings: Vec<(Node<'t>, bool)>,
    /// Each call with the function that holds it.
    pub calls: Vec<(Node<'t>, usize)>,
    /// Each `'base_uri' => …` of an array that is an argument.
    pub options: Vec<(Node<'t>, usize)>,
    /// The values of each name, with their function; 0 for the file.
    bindings: HashMap<String, Vec<(usize, Node<'t>)>>,
}

const BASE_KEYS: [&str; 3] = ["base_uri", "base_url", "baseUri"];

/// The name of a member of the object: `->base`.
pub(super) fn member(name: &str) -> String {
    format!("->{}", name.trim_start_matches('$'))
}

impl<'t> Collector<'t> {
    /// The value of a name in a function, else in the file; `None` for a
    /// name with two values there.
    pub(super) fn binding(&self, name: &str, scope: usize) -> Option<(usize, Node<'t>)> {
        let list = self.bindings.get(name)?;
        let of = |scope: usize| list.iter().filter(move |(at, _)| *at == scope);
        let at = if of(scope).next().is_some() { scope } else { 0 };
        let mut found = of(at);
        let one = found.next()?;
        found.next().is_none().then_some(*one)
    }

    fn bind(&mut self, name: String, scope: usize, value: Node<'t>) {
        self.bindings.entry(name).or_default().push((scope, value));
    }

    fn assignment(&mut self, node: Node<'t>, scope: usize, source: &str) {
        let (Some(left), Some(right)) = (
            node.child_by_field_name("left"),
            node.child_by_field_name("right"),
        ) else {
            return;
        };
        match left.kind() {
            "variable_name" => self.bind(text(left, source).to_owned(), scope, right),
            "member_access_expression" => {
                let of = left
                    .child_by_field_name("object")
                    .map(|of| text(of, source));
                if let (Some("$this"), Some(name)) = (of, left.child_by_field_name("name")) {
                    self.bind(member(text(name, source)), 0, right);
                }
            }
            _ => {}
        }
    }

    /// `$base = '…'` of a parameter, and `#[Autowire('…')]` of one that is a
    /// property too.
    fn parameter(&mut self, node: Node<'t>, scope: usize, source: &str) {
        let Some(name) = node.child_by_field_name("name") else {
            return;
        };
        let value = node
            .child_by_field_name("default_value")
            .or_else(|| autowired(node, source));
        let Some(value) = value else {
            return;
        };
        let name = text(name, source);
        self.bind(name.to_owned(), scope, value);
        if node.kind() == "property_promotion_parameter" {
            self.bind(member(name), 0, value);
        }
    }
}

/// The text of `#[Autowire('%kernel.project_dir%/content')]`.
fn autowired<'t>(parameter: Node<'t>, source: &str) -> Option<Node<'t>> {
    let mut stack = vec![parameter.child_by_field_name("attributes")?];
    while let Some(node) = stack.pop() {
        if node.kind() == "attribute" {
            let name = text(node.named_child(0)?, source);
            if name.rsplit('\\').next() == Some("Autowire") {
                let argument = node.child_by_field_name("parameters")?.named_child(0)?;
                return argument.named_child(
                    u32::try_from(argument.named_child_count())
                        .ok()?
                        .checked_sub(1)?,
                );
            }
        }
        let mut cursor = node.walk();
        if node.kind() != "attribute" {
            stack.extend(node.named_children(&mut cursor));
        }
    }
    None
}

/// Walks a tree one time.
pub(super) fn collect<'t>(tree: &'t Tree, source: &str) -> Collector<'t> {
    let mut found = Collector::default();
    // The functions around the node of the walk: their end and identifier.
    let mut scopes: Vec<(usize, usize)> = Vec::new();
    let mut above: Vec<Node<'t>> = Vec::new();
    let mut cursor = tree.walk();
    loop {
        let node = cursor.node();
        while scopes
            .last()
            .is_some_and(|(end, _)| *end <= node.start_byte())
        {
            scopes.pop();
        }
        let scope = scopes.last().map_or(0, |(_, id)| *id);
        let up = |at: usize| above.iter().rev().nth(at).map_or("", |node| node.kind());
        match node.kind() {
            "string" | "encapsed_string" => {
                let more = up(0) == "binary_expression" && cursor.field_name() == Some("left");
                found.strings.push((node, more));
            }
            "function_call_expression"
            | "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression"
            | "object_creation_expression" => found.calls.push((node, scope)),
            "method_declaration" | "function_definition" => {
                scopes.push((node.end_byte(), node.id()));
            }
            "assignment_expression" => found.assignment(node, scope, source),
            // The value is not the one of the first assignment.
            "augmented_assignment_expression" => found.assignment(node, scope, source),
            "simple_parameter" | "property_promotion_parameter" => {
                found.parameter(node, scope, source);
            }
            "property_element" | "const_element" => {
                let value = node
                    .child_by_field_name("default_value")
                    .or_else(|| node.named_child(1));
                if let (Some(name), Some(value)) = (node.named_child(0), value) {
                    let name = text(name, source);
                    let key = if node.kind() == "const_element" {
                        name.to_owned()
                    } else {
                        member(name)
                    };
                    found.bind(key, 0, value);
                }
            }
            "array_element_initializer" if up(1) == "argument" => {
                let key = node.named_child(0).map_or("", |key| text(key, source));
                if BASE_KEYS.contains(&key.trim_matches(['"', '\'']))
                    && let Some(value) = node.named_child(1)
                {
                    found.options.push((value, scope));
                }
            }
            _ => {}
        }
        if cursor.goto_first_child() {
            above.push(node);
            continue;
        }
        while !cursor.goto_next_sibling() {
            if !cursor.goto_parent() {
                return found;
            }
            above.pop();
        }
    }
}

/// The values of the arguments of a call, in order.
pub(super) fn values<'t>(call: Node<'t>) -> Vec<Node<'t>> {
    let mut cursor = call.walk();
    let list = call.child_by_field_name("arguments").or_else(|| {
        call.named_children(&mut cursor)
            .find(|child| child.kind() == "arguments")
    });
    let Some(list) = list else {
        return Vec::new();
    };
    let mut cursor = list.walk();
    list.named_children(&mut cursor)
        .filter(|node| node.kind() == "argument")
        .filter_map(|node| {
            let last = u32::try_from(node.named_child_count())
                .ok()?
                .checked_sub(1)?;
            node.named_child(last)
        })
        .collect()
}
