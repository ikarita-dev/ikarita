//! The tables that the app gives to its sign-in library: the ones in the schema of its adapter (35c). The library reads and writes them by itself.

use std::collections::BTreeSet;

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::blocks::walk;
use crate::parse::{JsFile, line_of, text};

/// The database of a sign-in library.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Adapter {
    /// The names of the tables in the code; none when the app gives the
    /// library the whole database.
    pub tables: Vec<String>,
    pub first: u32,
    pub last: u32,
}

/// The names that a library has for the tables of each sign-in. The other
/// tables of a schema belong to a plugin.
const OWN: [&str; 12] = [
    "user",
    "users",
    "usersTable",
    "session",
    "sessions",
    "sessionsTable",
    "account",
    "accounts",
    "accountsTable",
    "verification",
    "verifications",
    "verificationTokensTable",
];

/// The keys of the options that give the database.
const GIVES: [&str; 2] = ["adapter", "database"];

fn is_adapter(module: &str) -> bool {
    module.starts_with("better-auth/adapters")
        || module.starts_with("@next-auth/")
        || (module.starts_with("@auth/") || module.starts_with("@better-auth/"))
            && module.ends_with("-adapter")
}

/// The key of a pair, and the name that it has for the file.
fn given<'s>(node: Node<'_>, source: &'s str) -> Option<(&'s str, Option<&'s str>)> {
    if node.kind() == "shorthand_property_identifier" {
        let own = text(node, source);
        return Some((own, Some(own)));
    }
    let own = Some(node).filter(|own| own.kind() == "pair")?;
    let key = text(own.child_by_field_name("key")?, source).trim_matches(['"', '\'']);
    let value = own.child_by_field_name("value")?;
    let name = match value.kind() {
        "identifier" => Some(value),
        // `schema.users`.
        "member_expression" => value.child_by_field_name("property"),
        _ => None,
    };
    Some((key, name.map(|own| text(own, source))))
}

fn lines(node: Node<'_>) -> (u32, u32) {
    let last = u32::try_from(node.end_position().row).map_or(u32::MAX, |row| row + 1);
    (line_of(node), last)
}

/// The database that a file gives to the sign-in library.
pub(crate) fn adapter(top: &[Node<'_>], source: &str, file: &JsFile) -> Option<Adapter> {
    let own = file.taken.iter().filter(|own| is_adapter(&own.module));
    let calls: BTreeSet<&str> = own.map(|own| own.local.as_str()).collect();
    if calls.is_empty() && file.signs_in.is_empty() {
        return None;
    }
    let (mut called, mut named) = (None, None);
    for node in top {
        walk(*node, &mut |node| {
            let function = node.child_by_field_name("function");
            let is_call = node.kind() == "call_expression"
                && function.is_some_and(|own| calls.contains(text(own, source)));
            if is_call && called.is_none() {
                let mut tables = Vec::new();
                walk(node, &mut |own| {
                    if let Some((key, Some(name))) = given(own, source)
                        && OWN.contains(&key)
                    {
                        tables.push(name.to_owned());
                    }
                });
                let (first, last) = lines(node);
                called = Some(Adapter {
                    tables,
                    first,
                    last,
                });
            }
            let is_given = given(node, source).is_some_and(|(key, _)| GIVES.contains(&key));
            if is_given && !file.signs_in.is_empty() && named.is_none() {
                let (first, last) = lines(node);
                named = Some(Adapter {
                    tables: Vec::new(),
                    first,
                    last,
                });
            }
        });
    }
    called.or(named)
}
