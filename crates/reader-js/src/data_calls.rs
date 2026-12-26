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

/// Which library writes a query in this form.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub(crate) enum Form {
    /// `prisma.bike.create(…)`.
    Prisma,
    /// `db.select().from(bikes)`, `db.query.bikes.findMany()`.
    Drizzle,
}

/// A call that can be a query: the name of the model or of the table as the
/// code writes it. It counts only when a schema of the App has the name.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Query {
    pub name: String,
    pub form: Form,
    pub writes: bool,
    pub line: u32,
    /// The relations that it also reads.
    pub with: Vec<crate::relations::With>,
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

/// `export const config = { matcher: ["/bikes/:path*"] }`. An empty list says
/// that a pattern is no fixed text.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Matcher {
    pub patterns: Vec<String>,
    pub line: u32,
}

pub(crate) fn matcher(top: &[Node<'_>], source: &str) -> Option<Matcher> {
    let config = top
        .iter()
        .filter(|node| node.kind() == "export_statement")
        .filter_map(|node| node.child_by_field_name("declaration")?.named_child(0))
        .filter(|own| own.kind() == "variable_declarator")
        .find(|own| {
            let name = own.child_by_field_name("name");
            name.is_some_and(|own| text(own, source) == "config")
        })?;
    let mut value = config.child_by_field_name("value")?;
    if value.kind() != "object" {
        value = value.named_child(0)?;
    }
    let found = value_of(value, "matcher", source)?;
    let mut cursor = found.walk();
    let all: Vec<Node<'_>> = match found.kind() {
        "array" => found.named_children(&mut cursor).collect(),
        _ => vec![found],
    };
    let patterns: Option<Vec<String>> = all
        .into_iter()
        .filter(|own| own.kind() != "comment")
        .map(|own| match own.kind() {
            "object" => fixed_text(value_of(own, "source", source)?, source),
            _ => fixed_text(own, source),
        })
        .collect();
    Some(Matcher {
        patterns: patterns.unwrap_or_default(),
        line: line_of(found),
    })
}

/// The value of a key of an object.
fn value_of<'t>(object: Node<'t>, name: &str, source: &str) -> Option<Node<'t>> {
    let mut cursor = object.walk();
    object
        .named_children(&mut cursor)
        .filter(|own| own.kind() == "pair")
        .find(|own| {
            let key = own.child_by_field_name("key");
            key.is_some_and(|own| text(own, source).trim_matches(['"', '\'']) == name)
        })
        .and_then(|own| own.child_by_field_name("value"))
}

/// The methods that take a text of SQL.
const RAW: [&str; 6] = [
    "$queryRaw",
    "$queryRawUnsafe",
    "$executeRaw",
    "$executeRawUnsafe",
    "execute",
    "query",
];
const SQL: [&str; 5] = ["select ", "insert ", "update ", "delete ", "with "];

/// A query whose table the reader does not read: a text of SQL, and the table
/// that Supabase gets as a text.
pub(crate) fn open(node: Node<'_>, source: &str, file: &mut JsFile) {
    let Some(function) = node.child_by_field_name("function") else {
        return;
    };
    let argument = node.child_by_field_name("arguments");
    let first = argument.filter(|own| own.kind() != "template_string");
    let first = first.and_then(|own| own.named_child(0));
    let method = function.child_by_field_name("property");
    let method = method.map_or("", |own| text(own, source));
    let is_text = |own: Node<'_>| {
        let own = text(own, source).trim_start_matches(['`', '"', '\'']);
        let own = own.trim_start().to_ascii_lowercase();
        // `select 1` asks no table.
        let mut words = own.split_whitespace();
        let is_open = !own.starts_with("select ") || words.any(|word| word == "from");
        is_open && SQL.iter().any(|word| own.starts_with(word))
    };
    let is_raw = RAW.contains(&method)
        && (method.starts_with('$') || first.or(argument).is_some_and(is_text));
    let object = function.child_by_field_name("object");
    let is_supabase = method == "from"
        && first.is_some_and(|own| fixed_text(own, source).is_some())
        && object.is_some_and(|own| text(own, source).to_ascii_lowercase().contains("supabase"));
    let is_tag = function.kind() == "identifier"
        && text(function, source) == "sql"
        && argument.is_some_and(|own| own.kind() == "template_string" && is_text(own));
    if is_raw || is_supabase || is_tag {
        file.open.push(line_of(node));
    }
}

/// A request to an address in a variable of the code: `fetch(endpoint.url)`.
/// A parameter is no gap: the code that calls the function gives it.
pub(crate) fn blind(node: Node<'_>, source: &str, file: &mut JsFile) {
    let function = node.child_by_field_name("function");
    let arguments = node.child_by_field_name("arguments");
    let first = arguments.and_then(|own| own.named_child(0));
    let (Some(function), Some(first)) = (function, first) else {
        return;
    };
    if function.kind() != "identifier" || text(function, source) != "fetch" {
        return;
    }
    let mut root = first;
    while root.kind() == "member_expression" {
        let Some(object) = root.child_by_field_name("object") else {
            return;
        };
        root = object;
    }
    if !matches!(root.kind(), "identifier" | "this") {
        return;
    }
    let name = text(root, source);
    let mut up = node.parent();
    while let Some(own) = up {
        let given = ["parameters", "parameter"];
        let mut given = given.iter().filter_map(|key| own.child_by_field_name(key));
        if given.any(|own| names(own, name, source)) {
            return;
        }
        up = own.parent();
    }
    file.blind.push((line_of(node), name.to_owned()));
}

/// True when the parameters give this name.
fn names(node: Node<'_>, name: &str, source: &str) -> bool {
    let mut found = false;
    crate::blocks::walk(node, &mut |own| {
        let is_name = matches!(
            own.kind(),
            "identifier" | "shorthand_property_identifier_pattern"
        );
        found |= is_name && text(own, source) == name;
    });
    found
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
    let mut push = |name: Node<'_>, form: Form, writes: bool, with: Vec<crate::relations::With>| {
        file.queries.push(Query {
            name: text(name, source).to_owned(),
            form,
            writes,
            line: line_of(node),
            with,
        });
    };
    if (READS.contains(&method) || WRITES.contains(&method))
        && let Some(model) = object.child_by_field_name("property")
    {
        let with = first.map_or_else(Vec::new, |own| crate::relations::with(own, source));
        // Another library has such calls too: `stripe.checkout.sessions.create`.
        let above = object.child_by_field_name("object");
        let above = above.and_then(|own| own.child_by_field_name("property"));
        let form = match above.is_some_and(|own| text(own, source) == "query") {
            true => Form::Drizzle,
            false => Form::Prisma,
        };
        push(model, form, WRITES.contains(&method), with);
    }
    let table = first.filter(|arg| arg.kind() == "identifier");
    if let Some(table) = table
        && (FROM.contains(&method) || INTO.contains(&method))
    {
        push(table, Form::Drizzle, INTO.contains(&method), Vec::new());
    }
}
