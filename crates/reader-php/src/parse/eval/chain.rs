use tree_sitter::Node;

use super::super::value::{Arg, Base, Chain, Link, Value};
use super::super::{line_of, text};
use super::Eval;
use crate::jobs::laravel::is_time;

impl Eval<'_, '_> {
    pub(in crate::parse) fn args(&mut self, call: Node<'_>, room: usize) -> Vec<Arg> {
        let mut found = Vec::new();
        let Some(list) = arguments(call) else {
            return found;
        };
        let mut cursor = list.walk();
        for argument in list.named_children(&mut cursor) {
            if argument.kind() != "argument" {
                continue;
            }
            let last = u32::try_from(argument.named_child_count().saturating_sub(1)).unwrap_or(0);
            let Some(value) = argument.named_child(last) else {
                continue;
            };
            let name = argument
                .child_by_field_name("name")
                .filter(|name| name.id() != value.id());
            found.push(Arg {
                name: name.map(|name| text(name, self.source).to_owned()),
                value: self.value(value, room),
            });
        }
        found
    }

    /// The text of a call that sets the time of a schedule: `dailyAt('03:10')`.
    fn written(&self, call: Node<'_>, name: Node<'_>) -> Option<String> {
        let word = text(name, self.source);
        if !is_time(word) {
            return None;
        }
        let args = arguments(call).map_or("()", |list| text(list, self.source));
        let args: Vec<&str> = args.split_whitespace().collect();
        Some(format!("{word}{}", args.join(" ")))
    }

    /// The calls of a chain, from its last call to its start.
    pub(super) fn chain(&mut self, node: Node<'_>, room: usize) -> Value {
        let inner = room - 6;
        let mut links = Vec::new();
        let mut at = node;
        let base = loop {
            let name = at.child_by_field_name("name");
            match at.kind() {
                "member_call_expression" | "nullsafe_member_call_expression" => {
                    let name = name.unwrap_or(at);
                    links.push(Link {
                        name: text(name, self.source).to_owned(),
                        args: self.args(at, inner),
                        line: line_of(name),
                        written: self.written(at, name),
                    });
                    match at.child_by_field_name("object") {
                        Some(object) => at = object,
                        None => break Base::Other,
                    }
                }
                "scoped_call_expression" => {
                    let name = name.unwrap_or(at);
                    links.push(Link {
                        name: text(name, self.source).to_owned(),
                        args: self.args(at, inner),
                        line: line_of(at),
                        written: self.written(at, name),
                    });
                    let scope = at.child_by_field_name("scope");
                    break scope.map_or(Base::Other, |scope| {
                        Base::Class(self.names.class(text(scope, self.source)))
                    });
                }
                "function_call_expression" => {
                    let name = at.child_by_field_name("function").unwrap_or(at);
                    links.push(Link {
                        name: text(name, self.source).trim_start_matches('\\').to_owned(),
                        args: self.args(at, inner),
                        line: line_of(at),
                        written: self.written(at, name),
                    });
                    break Base::Free;
                }
                "object_creation_expression" => {
                    links.push(Link {
                        name: "new".to_owned(),
                        args: self.args(at, inner),
                        line: line_of(at),
                        written: None,
                    });
                    let class = at
                        .named_child(0)
                        .map_or("", |class| text(class, self.source));
                    break Base::New(self.names.class(class));
                }
                "parenthesized_expression" => match at.named_child(0) {
                    Some(inner) => at = inner,
                    None => break Base::Other,
                },
                "variable_name" => {
                    break Base::Var(text(at, self.source).trim_start_matches('$').to_owned());
                }
                "member_access_expression" => {
                    let object = at.child_by_field_name("object");
                    let own = object.is_some_and(|object| text(object, self.source) == "$this");
                    break match name {
                        Some(name) if own => Base::Var(text(name, self.source).to_owned()),
                        _ => Base::Other,
                    };
                }
                _ => break Base::Other,
            }
        };
        links.reverse();
        Value::Chain(Chain { base, links })
    }
}

/// The arguments of a call, of a `new` or of an attribute.
fn arguments(call: Node<'_>) -> Option<Node<'_>> {
    call.child_by_field_name("arguments")
        .or_else(|| call.child_by_field_name("parameters"))
        .or_else(|| {
            let mut cursor = call.walk();
            call.named_children(&mut cursor)
                .find(|child| child.kind() == "arguments")
        })
}
