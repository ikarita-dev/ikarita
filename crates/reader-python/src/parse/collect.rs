use std::collections::HashMap;

use tree_sitter::{Node, Tree};

use super::{bare, children, text};

/// The most calls and the most strings of one file.
const ITEMS: usize = 50_000;

/// The place of a name: a module, a class or a function.
struct Scope<'s> {
    above: usize,
    /// The name of a class; empty for each other place.
    class: &'s str,
}

/// The value of a name: the place where its code stands, the value, and true
/// for one in an `if`.
type Value<'t> = (usize, Node<'t>, bool);

/// What one more walk keeps for the addresses and the paths of a file
/// (32g): its calls, its strings, and the value of each name.
pub(super) struct Collector<'t, 's> {
    pub source: &'s str,
    scopes: Vec<Scope<'s>>,
    /// The value of each name; `None`
    /// for a name with two values in one place: no value is sure.
    values: HashMap<(usize, String), Option<Value<'t>>>,
    /// Each call with its place.
    pub calls: Vec<(Node<'t>, usize)>,
    /// Each string that is no docstring; true when more text follows it.
    pub strings: Vec<(Node<'t>, bool)>,
}

/// True for a string that stands alone: a docstring or a comment.
pub(super) fn is_alone(string: Node<'_>) -> bool {
    string
        .parent()
        .is_some_and(|parent| parent.kind() == "expression_statement")
}

/// True for a statement inside an `if` or a `try` of its function.
fn is_choice(node: Node<'_>) -> bool {
    let above = std::iter::successors(node.parent(), Node::parent);
    above
        .take_while(|node| !matches!(node.kind(), "function_definition" | "class_definition"))
        .any(|node| matches!(node.kind(), "if_statement" | "try_statement"))
}

impl<'t, 's> Collector<'t, 's> {
    pub(super) fn new(tree: &'t Tree, source: &'s str, limit: usize) -> Self {
        let mut found = Collector {
            source,
            scopes: vec![Scope {
                above: 0,
                class: "",
            }],
            values: HashMap::new(),
            calls: Vec::new(),
            strings: Vec::new(),
        };
        let mut cursor = tree.walk();
        // The places that the cursor is in, each with its depth.
        let mut open: Vec<(usize, u32)> = vec![(0, 0)];
        loop {
            let node = cursor.node();
            let full = found.calls.len() + found.strings.len() >= ITEMS;
            let depth = cursor.depth();
            let scope = open.last().map_or(0, |(scope, _)| *scope);
            let deeper = node.start_byte() < limit
                && !full
                && (depth == 0 || !node.is_error())
                && found.node(node, scope, depth, &mut open);
            if deeper && cursor.goto_first_child() {
                continue;
            }
            loop {
                while open.len() > 1 && open.last().is_some_and(|(_, at)| *at >= cursor.depth()) {
                    open.pop();
                }
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    return found;
                }
            }
        }
    }

    /// Keeps one node; false when its children give nothing.
    fn node(
        &mut self,
        node: Node<'t>,
        scope: usize,
        depth: u32,
        open: &mut Vec<(usize, u32)>,
    ) -> bool {
        match node.kind() {
            "comment" | "import_statement" | "import_from_statement" => return false,
            "string" | "concatenated_string" => {
                if !is_alone(node) {
                    let more = node.parent().is_some_and(|parent| {
                        parent.kind() == "binary_operator"
                            && parent.child_by_field_name("left").map(|left| left.id())
                                == Some(node.id())
                    });
                    self.strings.push((node, more));
                }
                // An f-string can hold a call. The parts of a string in
                // several parts are one string.
                return node.kind() == "string" && node.named_child_count() > 1;
            }
            "call" => self.calls.push((node, scope)),
            "class_definition" | "function_definition" | "lambda" => {
                let class = if node.kind() == "class_definition" {
                    let name = node.child_by_field_name("name");
                    name.map_or("", |name| text(name, self.source))
                } else {
                    ""
                };
                self.scopes.push(Scope {
                    above: scope,
                    class,
                });
                open.push((self.scopes.len() - 1, depth));
            }
            "decorated_definition" => self.property(node, scope),
            "assignment" | "named_expression" | "default_parameter" | "typed_default_parameter" => {
                self.assignment(node, scope)
            }
            _ => {}
        }
        true
    }

    fn assignment(&mut self, node: Node<'t>, scope: usize) {
        let left = node
            .child_by_field_name("left")
            .or_else(|| node.child_by_field_name("name"));
        let right = node
            .child_by_field_name("right")
            .or_else(|| node.child_by_field_name("value"));
        let (Some(left), Some(right)) = (left, right) else {
            return;
        };
        let name = text(left, self.source);
        let here = scope;
        let (scope, name) = match left.kind() {
            // `self.base` belongs to the class around the method.
            "attribute" if name.starts_with("self.") => {
                (self.class_of(scope).unwrap_or(0), name.to_owned())
            }
            "identifier" if !self.scopes[scope].class.is_empty() => (scope, format!("self.{name}")),
            "identifier" => (scope, name.to_owned()),
            _ => return,
        };
        // A value in an `if` after one outside it: the first is the default.
        let choice = is_choice(node);
        self.values
            .entry((scope, name))
            .and_modify(|value| {
                let default = value.is_some_and(|(.., first)| !first);
                if !(default && choice) {
                    *value = None;
                }
            })
            .or_insert(Some((here, right, choice)));
    }

    /// `@property def url(self): return "https://…"` is a value of the class.
    fn property(&mut self, node: Node<'t>, scope: usize) {
        let is_property = children(node).iter().any(|child| {
            child.kind() == "decorator" && text(*child, self.source).ends_with("property")
        });
        let value = || {
            let function = node.child_by_field_name("definition")?;
            let name = text(function.child_by_field_name("name")?, self.source);
            let body = children(function.child_by_field_name("body")?);
            let last = body.last().filter(|_| body.len() <= 2)?;
            let returns = last.kind() == "return_statement";
            let value = returns.then(|| children(*last).first().copied())??;
            Some((format!("self.{name}"), value))
        };
        if let Some((name, value)) = is_property.then(value).flatten() {
            let value = Some((scope, value, false));
            self.values.entry((scope, name)).or_insert(value);
        }
    }

    fn class_of(&self, mut scope: usize) -> Option<usize> {
        while scope != 0 {
            if !self.scopes[scope].class.is_empty() {
                return Some(scope);
            }
            scope = self.scopes[scope].above;
        }
        None
    }

    /// The one value of a name, with the place where it stands: `base`,
    /// `self.base`, `cls.BASE`, `Client.BASE`.
    pub(super) fn value(&self, name: &str, scope: usize) -> Option<(usize, Node<'t>)> {
        if let Some((object, last)) = name.split_once('.') {
            let class = if matches!(object, "self" | "cls") {
                self.class_of(scope)?
            } else {
                let found = self.scopes.iter().position(|scope| scope.class == object);
                found.filter(|_| !object.is_empty())?
            };
            let value = self.values.get(&(class, format!("self.{last}")))?;
            return value.map(|(at, value, _)| (at, value));
        }
        let mut at = scope;
        loop {
            if let Some(value) = self.values.get(&(at, name.to_owned())) {
                return value.map(|(at, value, _)| (at, value));
            }
            if at == 0 {
                return None;
            }
            at = self.scopes[at].above;
        }
    }

    /// The name of the function of a call: `get` of `client.get(…)`.
    pub(super) fn called(&self, call: Node<'t>) -> &'s str {
        let Some(function) = call.child_by_field_name("function") else {
            return "";
        };
        let name = match function.kind() {
            "attribute" => function.child_by_field_name("attribute"),
            "identifier" => Some(function),
            _ => None,
        };
        name.map_or("", |name| text(name, self.source))
    }
}

/// The parts of a string: each fixed text, and the expression of each `{…}`.
pub(super) enum Piece<'t, 's> {
    Text(&'s str),
    Value(Node<'t>),
}

/// The pieces of a string, or of strings side by side; `None` for bytes.
pub(super) fn pieces<'t, 's>(string: Node<'t>, source: &'s str) -> Option<Vec<Piece<'t, 's>>> {
    let list = match string.kind() {
        "string" => vec![string],
        "concatenated_string" => children(string),
        _ => return None,
    };
    let mut found = Vec::new();
    for string in list {
        let mut cursor = string.walk();
        for child in string.children(&mut cursor) {
            match child.kind() {
                "string_start" => {
                    if text(child, source).to_ascii_lowercase().contains('b') {
                        return None;
                    }
                }
                "string_content" => found.push(Piece::Text(text(child, source))),
                "interpolation" => {
                    if let Some(value) = child.child_by_field_name("expression") {
                        found.push(Piece::Value(bare(value)));
                    }
                }
                _ => {}
            }
        }
    }
    Some(found)
}
