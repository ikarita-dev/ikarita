//! The packages that the code gives a value of the environment, a key or an address: they are the client of something outside (35c).

use ikarita_model::{Ecosystem, Role, catalog};
use tree_sitter::Node;

use crate::parse::{TYPE_KINDS, text};
use crate::tsconfig::split_package;

/// The ends of the names of an option that says where the client goes, or who
/// it is.
const OPTIONS: [&str; 7] = ["key", "token", "secret", "url", "endpoint", "dsn", "host"];

/// The library of the pages, and the ones whose work the way has as steps of
/// its own.
const FOLLOWED: [&str; 5] = ["next", "react", "next-auth", "better-auth", "lucia"];

/// The clients that read their variable themselves: each call counts.
pub(crate) const READ_THEIR_OWN: [&str; 2] = ["@vercel/edge-config", "@vercel/kv"];

/// The libraries whose queries give the names of the tables.
const NAMES_TABLES: [&str; 2] = ["@prisma/client", "drizzle-orm"];

/// The name of the file that a call sets up as a client:
/// `new Axiom({ token })`, `twitter(process.env.KEY)`, `Redis.fromEnv()`.
pub(crate) fn client<'s>(node: Node<'_>, source: &'s str) -> Option<&'s str> {
    let (field, is_new) = match node.kind() {
        "new_expression" => ("constructor", true),
        "call_expression" => ("function", false),
        _ => return None,
    };
    let mut name = node.child_by_field_name(field)?;
    let last = name.child_by_field_name("property").unwrap_or(name);
    let last = text(last, source).to_lowercase();
    while name.kind() == "member_expression" {
        name = name.child_by_field_name("object")?;
    }
    let given = node.child_by_field_name("arguments");
    let is_client = last == "fromenv"
        || given.is_some_and(|own| {
            has_variable(own, source)
                || (is_new || last.ends_with("client")) && has_option(own, source)
        });
    (is_client && name.kind() == "identifier").then(|| text(name, source))
}

/// True when the arguments of a call have the value of a variable. A function
/// in them runs later, and `KEY: process.env.KEY` only passes the variable
/// on.
fn has_variable(node: Node<'_>, source: &str) -> bool {
    let is_function = matches!(node.kind(), "arrow_function" | "function_expression");
    if is_function || TYPE_KINDS.contains(&node.kind()) {
        return false;
    }
    if node.kind() == "member_expression" {
        let object = node.child_by_field_name("object");
        if object.is_some_and(|own| crate::env::is_object(own, source)) {
            let up = node.parent().and_then(|own| own.child_by_field_name("key"));
            let name = node.child_by_field_name("property");
            return up.map(|own| text(own, source)) != name.map(|own| text(own, source));
        }
    }
    let mut cursor = node.walk();
    let mut all = node.named_children(&mut cursor);
    all.any(|own| has_variable(own, source))
}

/// True for `{ url }` and `{ apiKey: profile.key }`, not for a value that
/// another call makes.
fn has_option(arguments: Node<'_>, source: &str) -> bool {
    let mut cursor = arguments.walk();
    let mut objects = arguments.named_children(&mut cursor);
    objects.any(|own| {
        let mut cursor = own.walk();
        let mut pairs = own.named_children(&mut cursor);
        own.kind() == "object"
            && pairs.any(|pair| {
                let key = pair.child_by_field_name("key").unwrap_or(pair);
                let key = text(key, source).to_lowercase();
                let value = pair.child_by_field_name("value");
                OPTIONS.iter().any(|end| key.ends_with(end))
                    && value.is_none_or(|own| own.kind() != "call_expression")
            })
    })
}

/// True for a module whose work the way of an address does not show: no
/// outside service of the catalog, and no engine with tables that the reader
/// names.
pub(crate) fn is_unseen(module: &str) -> bool {
    let (package, _) = split_package(module);
    if FOLLOWED.contains(&package) {
        return false;
    }
    let catalog = catalog();
    if !catalog.names(Ecosystem::Npm, module) {
        return true;
    }
    let rows = catalog.matches(Ecosystem::Npm, module, &[]);
    let mut targets = rows.iter().filter_map(|own| catalog.target(own.target?));
    let is_engine = |id: &str| {
        let mut all = catalog.packages().iter();
        all.any(|own| {
            own.target == Some(id) && NAMES_TABLES.contains(&split_package(own.package).0)
        })
    };
    targets.any(|own| own.role == Role::Data && !is_engine(own.id))
}

#[cfg(test)]
mod tests;
