use std::cell::LazyCell;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use super::names::Names;
use super::{arguments, bare, fixed_text, line_of, text};

/// What a name in a string names (32c, D623).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub(crate) enum RefKind {
    /// A model of Django: `Customer` or `customers.Customer`.
    Model,
    /// The model of `AUTH_USER_MODEL`.
    User,
    /// A module: `orders.urls`.
    Module,
    /// A class or a function by its path: `shop.auth.Backend`.
    Path,
    /// A class of the database models: `Customer`.
    Table,
}

/// One name in a string.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct StringRef {
    pub kind: RefKind,
    pub name: String,
    /// The call that holds it: `ForeignKey`.
    pub by: String,
    pub line: u32,
}

const RELATIONS: [&str; 7] = [
    "ForeignKey",
    "OneToOneField",
    "ManyToManyField",
    "ParentalKey",
    "ParentalManyToManyField",
    "TreeForeignKey",
    "GenericRelation",
];

/// The names in the strings of a call.
pub(super) fn of_call(node: Node<'_>, source: &str, names: &Names) -> Vec<StringRef> {
    let Some(function) = node.child_by_field_name("function") else {
        return Vec::new();
    };
    let last = match function.kind() {
        "attribute" => function
            .child_by_field_name("attribute")
            .map_or("", |name| text(name, source)),
        "identifier" => text(function, source),
        _ => return Vec::new(),
    };
    // Few calls have a name of the lists: only these need their arguments.
    let given = LazyCell::new(|| arguments(node, source));
    let one = |kind, name: String| StringRef {
        kind,
        name,
        by: last.to_owned(),
        line: line_of(node),
    };
    let fixed = |node: Option<Node<'_>>| node.and_then(|node| fixed_text(node, source));
    match last {
        _ if RELATIONS.contains(&last) => {
            let to = given.at(0, &["to"]);
            let user = to
                .and_then(|to| names.full(bare(to), source))
                .is_some_and(|full| full.ends_with("settings.AUTH_USER_MODEL"));
            // `users.id` of SQLAlchemy names a column of a table.
            let is_model = |name: &String| {
                let class = name.rsplit('.').next().unwrap_or_default();
                class.starts_with(|c: char| c.is_uppercase())
            };
            let mut found: Vec<StringRef> = [to, given.of(&["through"])]
                .into_iter()
                .filter_map(fixed)
                .filter(is_model)
                .map(|name| one(RefKind::Model, name))
                .collect();
            if user {
                found.push(one(RefKind::User, "settings.AUTH_USER_MODEL".to_owned()));
            }
            found
        }
        "get_user_model" => vec![one(RefKind::User, String::new())],
        "get_model" => {
            let name = match (
                fixed(given.at(0, &["app_label"])),
                fixed(given.at(1, &["model_name"])),
            ) {
                (Some(app), Some(model)) => format!("{app}.{model}"),
                (Some(both), None) if both.contains('.') => both,
                _ => return Vec::new(),
            };
            vec![one(RefKind::Model, name)]
        }
        "include" => {
            // `include(("orders.urls", "orders"))` has the module first.
            let first = given.plain.first().map(|node| bare(*node));
            let first = first.and_then(|node| match node.kind() {
                "tuple" => node.named_child(0),
                _ => Some(node),
            });
            fixed(first)
                .map(|name| one(RefKind::Module, name))
                .into_iter()
                .collect()
        }
        "import_string" | "send_task" => fixed(given.plain.first().copied())
            .filter(|name| name.contains('.'))
            .map(|name| one(RefKind::Path, name))
            .into_iter()
            .collect(),
        "relationship" => fixed(given.at(0, &["argument"]))
            .map(|name| {
                let class = name.rsplit('.').next().unwrap_or(&name).to_owned();
                one(RefKind::Table, class)
            })
            .into_iter()
            .collect(),
        _ => Vec::new(),
    }
}

/// The classes in the strings of the type of a field: `Mapped["Customer"]`,
/// `list["Item"]`, `"Item | None"`.
pub(super) fn of_type(node: Node<'_>, source: &str) -> Vec<StringRef> {
    let written = text(node, source);
    let mut found: Vec<StringRef> = Vec::new();
    for (at, piece) in written.split(['"', '\'']).enumerate() {
        if at % 2 == 0 {
            continue;
        }
        for word in piece.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            let class = word.starts_with(|c: char| c.is_uppercase())
                && !matches!(word, "None" | "List" | "Optional" | "Union" | "Mapped");
            if class {
                found.push(StringRef {
                    kind: RefKind::Table,
                    name: word.to_owned(),
                    by: "type".to_owned(),
                    line: line_of(node),
                });
            }
        }
    }
    found
}
