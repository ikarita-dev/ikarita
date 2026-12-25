//! What a file says about the tables of a database and about the side that runs it: the tables of Drizzle, the queries of Prisma and Drizzle, and `"use client"` or `"use server"`.

use serde::{Deserialize, Serialize};
use tree_sitter::Node;

use crate::parse::{JsFile, fixed_text, line_of, text};

/// The side that a directive at the top of a file proves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) enum Side {
    Browser,
    /// Each function that the file exports is a server action.
    Actions,
}

/// `export const bikes = pgTable("bikes", …)`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct TableOfCode {
    pub name: String,
    pub table: String,
    pub line: u32,
}

/// A call that can be a query: the name of the model or of the table as the
/// code writes it. It counts only when a schema of the App has the name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Query {
    pub name: String,
    pub writes: bool,
    pub line: u32,
}

const TABLES: [&str; 3] = ["pgTable", "mysqlTable", "sqliteTable"];

/// The methods of a model of Prisma, and of `db.query.<table>` of Drizzle.
const READS: [&str; 9] = [
    "findUnique",
    "findUniqueOrThrow",
    "findFirst",
    "findFirstOrThrow",
    "findMany",
    "count",
    "aggregate",
    "groupBy",
    "fields",
];
const WRITES: [&str; 9] = [
    "create",
    "createMany",
    "createManyAndReturn",
    "update",
    "updateMany",
    "updateManyAndReturn",
    "upsert",
    "delete",
    "deleteMany",
];
/// The methods of Drizzle whose first argument is the table.
const FROM: [&str; 5] = ["from", "innerJoin", "leftJoin", "rightJoin", "fullJoin"];
const INTO: [&str; 3] = ["insert", "update", "delete"];

/// The side of the directive before the first statement.
pub(crate) fn side(top: &[Node<'_>], source: &str) -> Option<Side> {
    for node in top.iter().filter(|node| node.kind() != "comment") {
        let first = node.named_child(0).filter(|own| own.kind() == "string");
        if node.kind() != "expression_statement" {
            return None;
        }
        match fixed_text(first?, source)?.as_str() {
            "use client" => return Some(Side::Browser),
            "use server" => return Some(Side::Actions),
            _ => {}
        }
    }
    None
}

/// The table or the query of one call.
pub(crate) fn node(node: Node<'_>, source: &str, file: &mut JsFile) {
    let Some(function) = node.child_by_field_name("function") else {
        return;
    };
    let first = node
        .child_by_field_name("arguments")
        .and_then(|arguments| arguments.named_child(0));
    if function.kind() == "identifier" && TABLES.contains(&text(function, source)) {
        let name = node
            .parent()
            .filter(|parent| parent.kind() == "variable_declarator")
            .and_then(|parent| parent.child_by_field_name("name"));
        if let (Some(name), Some(table)) = (name, first.and_then(|arg| fixed_text(arg, source))) {
            file.tables.push(TableOfCode {
                name: text(name, source).to_owned(),
                table,
                line: line_of(node),
            });
        }
        return;
    }
    let method = function.child_by_field_name("property");
    let object = function.child_by_field_name("object");
    let (Some(method), Some(object)) = (method.map(|own| text(own, source)), object) else {
        return;
    };
    let mut push = |name: Node<'_>, writes: bool| {
        file.queries.push(Query {
            name: text(name, source).to_owned(),
            writes,
            line: line_of(node),
        });
    };
    if (READS.contains(&method) || WRITES.contains(&method))
        && let Some(model) = object.child_by_field_name("property")
    {
        push(model, WRITES.contains(&method));
    }
    let table = first.filter(|arg| arg.kind() == "identifier");
    if let Some(table) = table
        && (FROM.contains(&method) || INTO.contains(&method))
    {
        push(table, INTO.contains(&method));
    }
}
