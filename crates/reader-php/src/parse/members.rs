use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::eval::{Eval, Members, ROOM};
use super::names::Names;
use super::value::{Arg, Base, HOLE, Value, argument};
use super::{PhpFile, line_of, text};

/// One method that a class declares itself.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Method {
    pub name: String,
    pub line: u32,
    pub public: bool,
}

/// One attribute that the reader knows, on a class or on a method (31e).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Attribute {
    /// The full name of the attribute.
    pub name: String,
    /// The name of its method; `None` for the class.
    pub method: Option<String>,
    pub args: Vec<Arg>,
    pub line: u32,
}

/// One call that names a view (31e, D578).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct ViewCall {
    /// The method, or the class of a static call and the method.
    pub call: String,
    /// The fixed names: two for a condition with two texts.
    pub names: Vec<String>,
    pub line: u32,
}

/// One `RecurringMessage::every('1 day', new Message())` of Symfony (31f).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Recurring {
    pub time: String,
    /// The class of the message; `None` when the text does not name it.
    pub class: Option<String>,
    pub line: u32,
}

/// The attributes whose arguments count, by their last word.
const ATTRIBUTES: [&str; 9] = [
    "AsCronTask",
    "AsPeriodicTask",
    "AsSchedule",
    "Route",
    "AsCommand",
    "Template",
    "Signature",
    "ApiResource",
    "Table",
];
/// The attributes of this bundle are routes too, with their method as name.
pub(crate) const REST_BUNDLE: &str = "FOS\\RestBundle\\Controller\\Annotations\\";
/// The methods of an object that name a view.
const VIEWS: [&str; 12] = [
    "view",
    "markdown",
    "render",
    "renderView",
    "renderForm",
    "renderBlock",
    "renderBlockView",
    "stream",
    "htmlTemplate",
    "textTemplate",
    "setTemplate",
    "text",
];
/// The arguments of `new Content(…)` of Laravel.
const CONTENT: [&str; 4] = ["view", "html", "text", "markdown"];

/// What the members of the classes of a file need from the walk.
pub(super) struct Seen<'a, 't> {
    pub source: &'a str,
    pub names: &'a Names,
    pub members: &'a Members<'t>,
    pub above: &'a [Node<'t>],
}

impl Seen<'_, '_> {
    fn args(&self, node: Node<'_>) -> Vec<Arg> {
        Eval::new(self.source, self.names, self.members).args(node, ROOM)
    }

    /// The method around the node, when no class with no name is between
    /// them.
    fn method(&self) -> Option<Node<'_>> {
        self.above
            .iter()
            .rev()
            .find(|node| matches!(node.kind(), "method_declaration" | "anonymous_class"))
            .filter(|node| node.kind() == "method_declaration")
            .copied()
    }

    /// Takes the facts of one node.
    pub(super) fn take(&self, kind: &str, node: Node<'_>, file: &mut PhpFile) {
        super::setting_names::read(kind, node, self.source, file);
        super::inside::take(kind, node, self, &mut file.inside);
        match kind {
            "method_declaration" => self.declared(node, file),
            "attribute" => self.attribute(node, file),
            "return_statement" => self.default_name(node, file),
            "function_call_expression"
            | "member_call_expression"
            | "nullsafe_member_call_expression"
            | "scoped_call_expression"
            | "object_creation_expression" => self.call(node, file),
            _ => {}
        }
    }

    /// True when the node is directly in a class with a name.
    pub(super) fn in_class(&self) -> bool {
        self.above
            .iter()
            .rev()
            .nth(1)
            .is_some_and(|class| class.kind().ends_with("_declaration"))
    }

    fn declared(&self, node: Node<'_>, file: &mut PhpFile) {
        let (Some(name), true) = (node.child_by_field_name("name"), self.in_class()) else {
            return;
        };
        let mut cursor = node.walk();
        let public = !node.named_children(&mut cursor).any(|child| {
            child.kind() == "visibility_modifier" && text(child, self.source) != "public"
        });
        if let Some(decl) = file.decls.last_mut() {
            decl.methods.push(Method {
                name: text(name, self.source).to_owned(),
                line: line_of(name),
                public,
            });
        }
    }

    fn attribute(&self, node: Node<'_>, file: &mut PhpFile) {
        let Some(name) = node.named_child(0) else {
            return;
        };
        let full = self.names.class(text(name, self.source));
        let known = ATTRIBUTES.contains(&full.rsplit('\\').next().unwrap_or_default());
        if !known && !full.starts_with(REST_BUNDLE) {
            return;
        }
        // Its group, its list, and what they belong to.
        let method = match self.above.iter().rev().nth(2) {
            Some(owner) if owner.kind() == "method_declaration" => owner
                .child_by_field_name("name")
                .map(|name| text(name, self.source).to_owned()),
            Some(owner) if owner.kind() == "class_declaration" => None,
            _ => return,
        };
        if let Some(decl) = file.decls.last_mut() {
            decl.attributes.push(Attribute {
                name: full,
                method,
                args: self.args(node),
                line: line_of(node),
            });
        }
    }

    /// The text that `defaultName()` of a command of CakePHP returns.
    fn default_name(&self, node: Node<'_>, file: &mut PhpFile) {
        let is_name = self
            .method()
            .and_then(|method| method.child_by_field_name("name"))
            .is_some_and(|name| text(name, self.source) == "defaultName");
        let (true, Some(value), Some(decl)) = (is_name, node.named_child(0), file.decls.last_mut())
        else {
            return;
        };
        let value = Eval::new(self.source, self.names, self.members).value(value, ROOM);
        decl.texts.push(("defaultName()".to_owned(), value.open()));
    }

    /// The texts of the members of the first class that name a command.
    pub(super) fn texts(&self, file: &mut PhpFile) {
        let Some(decl) = file.decls.first_mut() else {
            return;
        };
        for name in ["$signature", "$name", "$defaultName"] {
            if let Some(value) = self.members.get(name).copied() {
                let value = Eval::new(self.source, self.names, self.members).value(value, ROOM);
                decl.texts.push((name.to_owned(), value.open()));
            }
        }
    }

    /// The time and the message; the message inside another one, for example
    /// inside `new RedispatchMessage(…)`.
    fn recurring(&self, node: Node<'_>) -> Recurring {
        let args = self.args(node);
        let mut class = None;
        let mut message = args.get(1).map(|arg| &arg.value);
        while let Some(Value::Chain(chain)) = message {
            let (Base::New(name), Some(link)) = (&chain.base, chain.links.first()) else {
                break;
            };
            class = Some(name.clone());
            message = link.args.first().map(|arg| &arg.value);
        }
        Recurring {
            time: args
                .first()
                .map_or(HOLE.to_string(), |arg| arg.value.open()),
            class,
            line: line_of(node),
        }
    }

    fn call(&self, node: Node<'_>, file: &mut PhpFile) {
        let field = |name: &str| {
            node.child_by_field_name(name)
                .map_or("", |node| text(node, self.source))
        };
        let (call, argument_name) = match node.kind() {
            "function_call_expression" => match field("function").trim_start_matches('\\') {
                "view" => ("view()".to_owned(), "view"),
                "inertia" => ("Inertia::render".to_owned(), "component"),
                _ => return,
            },
            "scoped_call_expression" => match (last(field("scope")), field("name")) {
                ("View", "make") => ("view()".to_owned(), "view"),
                ("RecurringMessage", "every" | "cron") => {
                    file.recurring.push(self.recurring(node));
                    return;
                }
                ("Inertia", "render") => ("Inertia::render".to_owned(), "component"),
                _ => return,
            },
            "object_creation_expression" => {
                let class = node.named_child(0).map_or("", |n| text(n, self.source));
                if last(class) == "Content" {
                    let args = self.args(node);
                    for name in CONTENT {
                        let at = if name == "view" { 0 } else { usize::MAX };
                        if let Some(value) = argument(&args, at, name) {
                            file.views.push(ViewCall {
                                call: "view()".to_owned(),
                                names: vec![value.open()],
                                line: line_of(node),
                            });
                        }
                    }
                }
                return;
            }
            _ => match field("name") {
                "add" => {
                    let args = self.args(node);
                    if let [name, class] = args.as_slice()
                        && let (Some(name), Value::Class(class)) = (name.value.text(), &class.value)
                    {
                        file.added.push((name.to_owned(), class.clone()));
                    }
                    return;
                }
                "setName" if field("object") == "$this" => {
                    let args = self.args(node);
                    if let (Some(value), Some(decl)) = (args.first(), file.decls.last_mut()) {
                        decl.texts
                            .push(("setName()".to_owned(), value.value.open()));
                    }
                    return;
                }
                "make" if field("object") == "view()" => ("view()".to_owned(), "view"),
                name if VIEWS.contains(&name) => {
                    let own = if field("object") == "$this" {
                        "$this->"
                    } else {
                        "->"
                    };
                    (format!("{own}{name}"), "view")
                }
                _ => return,
            },
        };
        let Some(value) = argument_node(node, argument_name, self.source) else {
            return;
        };
        let sides = match value.kind() {
            "conditional_expression" => ["body", "alternative"]
                .iter()
                .filter_map(|side| value.child_by_field_name(side))
                .collect(),
            _ => vec![value],
        };
        let mut eval = Eval::new(self.source, self.names, self.members);
        let names: Vec<String> = sides
            .into_iter()
            .map(|side| eval.value(side, ROOM).open())
            .collect();
        // Another object can have a method of this name: only a text counts.
        let fixed = !names.iter().any(|name| name.contains(HOLE));
        if fixed || !call.starts_with("->") {
            file.views.push(ViewCall {
                call,
                names,
                line: line_of(node),
            });
        }
    }
}

/// The value of the argument with this name, else of the first one.
fn argument_node<'t>(call: Node<'t>, name: &str, source: &str) -> Option<Node<'t>> {
    let list = call.child_by_field_name("arguments")?;
    let mut cursor = list.walk();
    let args: Vec<Node<'t>> = list
        .named_children(&mut cursor)
        .filter(|node| node.kind() == "argument")
        .collect();
    let named = |arg: &&Node<'t>| {
        arg.child_by_field_name("name")
            .is_some_and(|node| text(node, source) == name)
    };
    let first = || {
        args.first()
            .filter(|arg| arg.child_by_field_name("name").is_none())
    };
    let arg = args.iter().find(named).or_else(first)?;
    arg.named_child(u32::try_from(arg.named_child_count().checked_sub(1)?).ok()?)
}

fn last(name: &str) -> &str {
    name.rsplit('\\').next().unwrap_or(name)
}
