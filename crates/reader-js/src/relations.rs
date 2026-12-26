//! The other tables that a query reads: `include: { team: true }` of Prisma and `with: { team: true }` of Drizzle, and the relations of a Drizzle schema that say which table such a name is (35c).

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::blocks::walk;
use crate::parse::{JsFile, text};

/// `relations(teams, ({ many }) => ({ members: many(teamMembers) }))`: the
/// names of the code.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Relation {
    pub table: String,
    pub name: String,
    pub to: String,
}

/// One relation that a query reads.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) struct With {
    /// The names from the table of the query to the relation. The last one is
    /// empty when the code gives the relations in a variable.
    pub path: Vec<String>,
    /// False when a variable decides if the query reads it.
    pub sure: bool,
    /// The name can also be the one of a column: `select: { name: true }`.
    pub is_column: bool,
}

fn key(node: Node<'_>, source: &str) -> Option<String> {
    let own = match node.kind() {
        "pair" => node.child_by_field_name("key")?,
        "shorthand_property_identifier" => node,
        _ => return None,
    };
    let is_name = matches!(
        own.kind(),
        "property_identifier" | "string" | "shorthand_property_identifier"
    );
    is_name.then(|| text(own, source).trim_matches(['"', '\'']).to_owned())
}

fn children(node: Node<'_>) -> Vec<Node<'_>> {
    let mut cursor = node.walk();
    let all = node.named_children(&mut cursor);
    all.filter(|own| own.kind() != "comment").collect()
}

/// The relations that the argument of a query reads.
pub(crate) fn with(argument: Node<'_>, source: &str) -> Vec<With> {
    let mut found = Vec::new();
    inside(argument, source, &[], &mut found);
    found.sort();
    found.dedup();
    found
}

fn inside(query: Node<'_>, source: &str, path: &[String], found: &mut Vec<With>) {
    if query.kind() != "object" {
        return;
    }
    for own in children(query) {
        let Some(word) = key(own, source) else {
            continue;
        };
        let is_column = word == "select";
        if !is_column && word != "include" && word != "with" {
            continue;
        }
        let given = |found: &mut Vec<With>| {
            let mut path = path.to_vec();
            path.push(String::new());
            found.push(With {
                path,
                sure: true,
                is_column,
            });
        };
        let value = own.child_by_field_name("value");
        let Some(all) = value.filter(|own| own.kind() == "object") else {
            given(found);
            continue;
        };
        for own in children(all) {
            let Some(name) = key(own, source) else {
                given(found);
                continue;
            };
            let value = own.child_by_field_name("value");
            // The number of the rows of each relation of Prisma.
            if name == "_count" {
                if let Some(value) = value {
                    inside(value, source, path, found);
                }
                continue;
            }
            let kind = value.map_or("", |own| own.kind());
            if kind == "false" {
                continue;
            }
            let mut path = path.to_vec();
            path.push(name);
            found.push(With {
                path: path.clone(),
                sure: matches!(kind, "true" | "object"),
                is_column,
            });
            if let Some(value) = value {
                inside(value, source, &path, found);
            }
        }
    }
}

/// The relations of a Drizzle schema, from the call `relations(table, …)`.
pub(crate) fn relations(node: Node<'_>, source: &str, file: &mut JsFile) {
    let function = node.child_by_field_name("function");
    if function.is_none_or(|own| text(own, source) != "relations") {
        return;
    }
    let arguments = node.child_by_field_name("arguments").map(children);
    let Some([table, all, ..]) = arguments.as_deref() else {
        return;
    };
    if table.kind() != "identifier" {
        return;
    }
    walk(*all, &mut |node| {
        let value = (node.kind() == "pair")
            .then(|| node.child_by_field_name("value"))
            .flatten();
        let Some(value) = value.filter(|own| own.kind() == "call_expression") else {
            return;
        };
        let kind = value.child_by_field_name("function");
        let is_relation = kind.is_some_and(|own| ["one", "many"].contains(&text(own, source)));
        let to = value.child_by_field_name("arguments").map(children);
        let to = to.and_then(|own| own.first().copied());
        let to = to.filter(|own| is_relation && own.kind() == "identifier");
        if let (Some(to), Some(name)) = (to, key(node, source)) {
            file.relations.push(Relation {
                table: text(*table, source).to_owned(),
                name,
                to: text(to, source).to_owned(),
            });
        }
    });
}
