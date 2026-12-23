use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::databases::{EngineWord, How, of_type, scheme};
use super::doc::{self, Doc, docstring};
use super::env::{EnvRead, is_name};
use super::expr::{Eval, Expr};
use super::names::Names;
use super::web::{Function, functions};
use super::{arguments, bare, children, fixed_text, line_of, text};

/// One class of the top level of a file.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Class {
    pub name: String,
    pub line: u32,
    /// The full names of its bases.
    pub bases: Vec<String>,
    /// True for `table=True` of `SQLModel`.
    pub table: bool,
    /// `name` and `label` of an `AppConfig` of Django.
    pub app_name: Option<String>,
    pub app_label: Option<String>,
    /// True when the class is at least half of the code of its file.
    pub main: bool,
    pub doc: Option<Doc>,
    pub methods: Vec<Function>,
    /// The fixed values of its fields: `template_name`, `model`.
    pub fields: Vec<(String, Expr)>,
}

/// The bases and the named arguments of a class.
fn head<'t, 's>(
    class: Node<'t>,
    source: &'s str,
    names: &Names,
) -> (Vec<String>, Vec<(&'s str, Node<'t>)>) {
    let mut bases = Vec::new();
    let mut named = Vec::new();
    for item in class
        .child_by_field_name("superclasses")
        .map(children)
        .unwrap_or_default()
    {
        if item.kind() == "keyword_argument" {
            if let (Some(name), Some(value)) = (
                item.child_by_field_name("name"),
                item.child_by_field_name("value"),
            ) {
                named.push((text(name, source), value));
            }
            continue;
        }
        // `Base[int]` has the base `Base`; `declarative_base()` its function.
        let item = match item.kind() {
            "subscript" => item.child_by_field_name("value").unwrap_or(item),
            "call" => item.child_by_field_name("function").unwrap_or(item),
            _ => item,
        };
        bases.extend(names.full(item, source));
    }
    (bases, named)
}

/// The assignments directly in the body of a class.
fn fields(class: Node<'_>) -> Vec<Node<'_>> {
    class
        .child_by_field_name("body")
        .map(children)
        .unwrap_or_default()
        .into_iter()
        .filter(|statement| statement.kind() == "expression_statement")
        .filter_map(|statement| statement.named_child(0))
        .filter(|inner| inner.kind() == "assignment")
        .collect()
}

/// The fields of a class whose value a route or a template can need: a
/// short text, a name or a list of texts.
fn values(class: Node<'_>, source: &str, eval: &mut Eval<'_>) -> Vec<(String, Expr)> {
    fields(class)
        .into_iter()
        .filter_map(|field| {
            let left = field.child_by_field_name("left")?;
            let right = bare(field.child_by_field_name("right")?);
            let name = text(left, source);
            let kept = match right.kind() {
                "string" | "concatenated_string" => right.byte_range().len() <= 200,
                "identifier" | "attribute" => name == "model",
                "list" | "tuple" => name == "http_method_names",
                _ => false,
            };
            kept.then(|| (name.to_owned(), eval.expr(right)))
        })
        .collect()
}

pub(super) fn class(
    node: Node<'_>,
    source: &str,
    names: &Names,
    eval: &mut Eval<'_>,
) -> Option<Class> {
    let name = node.child_by_field_name("name")?;
    let (bases, named) = head(node, source, names);
    let mut class = Class {
        name: text(name, source).to_owned(),
        line: line_of(name),
        table: named
            .iter()
            .any(|(name, value)| *name == "table" && text(*value, source) == "True"),
        app_name: None,
        app_label: None,
        main: false,
        doc: node
            .child_by_field_name("body")
            .and_then(|body| docstring(body, source))
            .and_then(|node| doc::doc(node, source)),
        bases,
        methods: node
            .child_by_field_name("body")
            .map(|body| functions(body, eval))
            .unwrap_or_default(),
        fields: values(node, source, eval),
    };
    if class.bases.iter().any(|base| base.ends_with("AppConfig")) {
        for field in fields(node) {
            let (Some(left), Some(right)) = (
                field.child_by_field_name("left"),
                field.child_by_field_name("right"),
            ) else {
                continue;
            };
            match text(left, source) {
                "name" => class.app_name = fixed_text(right, source),
                "label" => class.app_label = fixed_text(right, source),
                _ => {}
            }
        }
    }
    Some(class)
}

/// What the fields of a settings class of pydantic read (32d, D627).
#[derive(Default)]
pub(super) struct Reads {
    pub env: Vec<EnvRead>,
    pub engines: Vec<EngineWord>,
}

/// True for a class whose fields are variables of the environment.
pub(super) fn is_settings(node: Node<'_>, source: &str, names: &Names) -> bool {
    head(node, source, names)
        .0
        .iter()
        .any(|base| base.rsplit('.').next() == Some("BaseSettings"))
}

pub(super) fn settings(node: Node<'_>, source: &str) -> Reads {
    let mut reads = Reads::default();
    let mut prefix = String::new();
    let fields = fields(node);
    for field in &fields {
        let left = field.child_by_field_name("left");
        if left.is_some_and(|left| text(left, source) == "model_config")
            && let Some(value) = field.child_by_field_name("right")
        {
            prefix = arguments(value, source)
                .of(&["env_prefix"])
                .and_then(|node| fixed_text(node, source))
                .unwrap_or_default();
        }
    }
    for field in fields {
        let Some(left) = field.child_by_field_name("left") else {
            continue;
        };
        let name = text(left, source);
        // A field has a type; a name that starts with `_` is private.
        let Some(kind) = field.child_by_field_name("type") else {
            continue;
        };
        if left.kind() != "identifier" || name.starts_with('_') || name == "model_config" {
            continue;
        }
        let kind = text(kind, source);
        if kind.starts_with("ClassVar") {
            continue;
        }
        let value = field.child_by_field_name("right").map(bare);
        let alias = value
            .filter(|value| value.kind() == "call")
            .and_then(|call| {
                let given = arguments(call, source);
                fixed_text(given.of(&["validation_alias", "alias", "env"])?, source)
            });
        let variable = alias.unwrap_or_else(|| format!("{prefix}{name}").to_ascii_uppercase());
        let line = line_of(left);
        if is_name(&variable) {
            reads.env.push(EnvRead {
                name: Some(variable),
                line,
            });
        }
        let word = kind
            .split(|c: char| !(c.is_alphanumeric() || c == '_'))
            .find_map(of_type)
            .map(|engine| (engine, How::Address));
        let default = value
            .and_then(|value| scheme(value, source))
            .map(|engine| (engine, How::Default));
        if let Some((engine, how)) = word.or(default) {
            reads.engines.push(EngineWord {
                engine: engine.to_owned(),
                how,
                line,
            });
        }
    }
    reads
}
