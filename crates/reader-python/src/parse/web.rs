use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::expr::{Call, Eval, Expr};
use super::walk::Walk;
use super::{bare, children, line_of, text};

/// The most expressions of one file that count (32f).
pub(super) const EXPRESSIONS: usize = 60_000;

/// A name that gets a value: an app, a router, a list of routes, a prefix.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Set {
    /// The name as the code writes it: `router`, `self.router`.
    pub name: String,
    pub value: Expr,
    pub line: u32,
    /// True inside an `if` or a `try`.
    pub choice: bool,
    /// True for `+=`, `append` and `extend`.
    pub add: bool,
}

/// A call or a decorator that adds a route, a command or a tool.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Act {
    pub call: Call,
    /// The function or the class below a decorator, and its line.
    pub def: Option<(String, u32)>,
}

/// One call that shows a template, with the arguments that can be its name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Shown {
    /// The full name of the function.
    pub by: String,
    pub names: Vec<Expr>,
    pub line: u32,
}

/// What a file says about routes, commands, tools and templates.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Web {
    pub sets: Vec<Set>,
    pub acts: Vec<Act>,
    pub shown: Vec<Shown>,
    /// The functions of the top level, with the decorators that say the
    /// methods of a route.
    pub functions: Vec<Function>,
    /// The first line that gives a program sub-commands with `argparse`.
    pub argparse: Option<u32>,
    /// True when the file runs as a program: `if __name__ == "__main__":`.
    pub runs: bool,
}

/// One function or method.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Function {
    pub name: String,
    pub line: u32,
    /// The decorators of `METHODS`.
    pub decorators: Vec<Call>,
    /// The parameter that each value of a small function ends with.
    pub end: Option<usize>,
}

/// The decorators that say which methods a view answers, or that make a
/// method of a view set a route.
const METHODS: [&str; 7] = [
    "require_GET",
    "require_POST",
    "require_safe",
    "require_http_methods",
    "api_view",
    "action",
    "route",
];

/// The decorators that add something.
const DECORATORS: [&str; 20] = [
    "task",
    "shared_task",
    "get",
    "post",
    "put",
    "patch",
    "delete",
    "options",
    "head",
    "trace",
    "api_route",
    "route",
    "websocket",
    "tool",
    "resource",
    "prompt",
    "command",
    "group",
    "callback",
    "expose",
];

/// The calls that add something.
const CALLS: [&str; 15] = [
    "import_server",
    "include_router",
    "register_blueprint",
    "mount",
    "add_api_route",
    "add_api_websocket_route",
    "add_url_rule",
    "add_tool",
    "add_command",
    "add_typer",
    "add_resource",
    "register",
    "Page",
    "Tool",
    "NestedSimpleRouter",
];

/// The calls that show a template, and the places of its name.
const TEMPLATES: [(&str, &[usize]); 6] = [
    ("render", &[1]),
    ("render_to_string", &[0]),
    ("get_template", &[0]),
    ("render_template", &[0]),
    ("TemplateResponse", &[0, 1]),
    ("SimpleTemplateResponse", &[0]),
];

/// The functions and the methods of a body, with their decorators.
pub(super) fn functions(body: Node<'_>, eval: &mut Eval<'_>) -> Vec<Function> {
    children(body)
        .into_iter()
        .filter_map(|statement| {
            let decorated = statement.kind() == "decorated_definition";
            let function = if decorated {
                statement.child_by_field_name("definition")?
            } else {
                statement
            };
            if function.kind() != "function_definition" {
                return None;
            }
            let name = function.child_by_field_name("name")?;
            let decorators = if decorated {
                decorators(statement, eval, &METHODS)
            } else {
                Vec::new()
            };
            Some(Function {
                name: text(name, eval.source).to_owned(),
                line: line_of(name),
                decorators,
                end: super::returns::end_of(function, eval.source),
            })
        })
        .collect()
}

/// The decorators whose last name is in the list, as calls.
fn decorators(node: Node<'_>, eval: &mut Eval<'_>, names: &[&str]) -> Vec<Call> {
    children(node)
        .into_iter()
        .filter(|child| child.kind() == "decorator")
        .filter_map(|decorator| {
            let inner = bare(*children(decorator).first()?);
            let function = if inner.kind() == "call" {
                inner.child_by_field_name("function")?
            } else {
                inner
            };
            let full = eval.names.full(function, eval.source)?;
            let last = full.rsplit('.').next().unwrap_or_default();
            // `@close.mapping.delete` gives an action one more method.
            let mapping = names.len() == METHODS.len() && full.contains(".mapping.");
            if !names.contains(&last) && !mapping {
                return None;
            }
            Some(if inner.kind() == "call" {
                eval.call(inner, 20)
            } else {
                Call {
                    name: full,
                    line: line_of(inner),
                    ..Call::default()
                }
            })
        })
        .collect()
}

impl Walk<'_> {
    /// The decorators of a function or a class that add something.
    pub(super) fn decorated(&mut self, node: Node<'_>) {
        let Some(definition) = node.child_by_field_name("definition") else {
            return;
        };
        let Some(name) = definition.child_by_field_name("name") else {
            return;
        };
        let def = (text(name, self.source).to_owned(), line_of(name));
        let calls = self.eval(|eval| decorators(node, eval, &DECORATORS));
        self.file.web.acts.extend(calls.into_iter().map(|call| Act {
            call,
            def: Some(def.clone()),
        }));
    }

    /// A call that adds something, or that shows a template.
    pub(super) fn act(&mut self, node: Node<'_>, last: &str, above: &[&'static str]) {
        if above.last() == Some(&"decorator") {
            return;
        }
        if last == "add_subparsers" {
            self.file.web.argparse.get_or_insert(line_of(node));
        }
        if matches!(last, "append" | "extend") {
            let call = self.eval(|eval| eval.call(node, 20));
            let object = call.object();
            let value = call.args.first().cloned();
            if let Some(value) = value {
                if object.ends_with("urlpatterns") {
                    let value = if last == "append" {
                        Expr::List(vec![value])
                    } else {
                        value
                    };
                    self.file.web.sets.push(Set {
                        name: object.to_owned(),
                        value,
                        line: line_of(node),
                        choice: false,
                        add: true,
                    });
                } else if object.ends_with(".registry") {
                    self.file.web.acts.push(Act { call, def: None });
                }
            }
            return;
        }
        // Flask-RESTful, and the `add_org_resource` of an app.
        let resource = last.starts_with("add_") && last.ends_with("_resource");
        if CALLS.contains(&last) || resource {
            let call = self.eval(|eval| eval.call(node, 20));
            let first = call.at(0, &["prefix"]);
            let text = matches!(first, Some(Expr::Text(_) | Expr::Join(_)));
            if last != "register" || text {
                self.file.web.acts.push(Act { call, def: None });
            }
            return;
        }
        if let Some((_, places)) = TEMPLATES.iter().find(|(name, _)| *name == last) {
            let call = self.eval(|eval| eval.call(node, 6));
            let by = if call.name.is_empty() {
                last.to_owned()
            } else {
                call.name.clone()
            };
            let mut names: Vec<Expr> = places
                .iter()
                .filter_map(|place| call.args.get(*place).cloned())
                .collect();
            names.extend(
                call.of(&["name", "template_name", "template_name_or_list"])
                    .cloned(),
            );
            self.file.web.shown.push(Shown {
                by,
                names,
                line: call.line,
            });
        }
    }
}
