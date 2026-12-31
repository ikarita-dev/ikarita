//! The files of CakePHP and of Laravel that only name a type of the database
//! code (33i): an entity, a rule, the type of a query or of a model. Such a
//! file asks no table.

use crate::parse::{Ask, PhpFile};
use crate::used::starts;

/// The classes whose use opens a table or the database.
const ASKS: [&str; 4] = [
    "Cake\\Datasource\\ConnectionManager",
    "Cake\\Datasource\\FactoryLocator",
    "Cake\\ORM\\Locator\\TableLocator",
    "Cake\\ORM\\TableRegistry",
];
/// The methods that give a table or a connection, or that ask a table. Names
/// that other objects have too, such as `get`, are not here.
const METHODS: [&str; 22] = [
    "deleteall",
    "deletemany",
    "deletemanyorfail",
    "deleteorfail",
    "deletequery",
    "fetchtable",
    "find",
    "findorcreate",
    "getconnection",
    "gettablelocator",
    "insertquery",
    "loadinto",
    "loadmodel",
    "save",
    "savemany",
    "savemanyorfail",
    "saveorfail",
    "selectquery",
    "tablelocator",
    "updateall",
    "updatequery",
    "query",
];

/// The classes of Laravel that ask the database with no model.
const LARAVEL_ASKS: [&str; 4] = [
    "Illuminate\\Support\\Facades\\DB",
    "Illuminate\\Support\\Facades\\Schema",
    "Illuminate\\Database\\Capsule",
    "Illuminate\\Database\\DatabaseManager",
];
/// The methods of a connection of Laravel that ask it.
const OF_CONNECTION: [&str; 9] = [
    "begintransaction",
    "delete",
    "insert",
    "select",
    "statement",
    "table",
    "transaction",
    "unprepared",
    "update",
];

/// True for a file whose use of a framework only names a type of its database
/// code. The tables that the reader finds in the calls count more.
pub(crate) fn only_names(package: &str, file: &PhpFile) -> bool {
    match package {
        "cakephp/cakephp" => !asks_a_table(file),
        "laravel/framework" => !asks_with_no_model(file),
        _ => false,
    }
}

/// True for a file of Laravel that asks the database itself. The calls of a
/// model are the tables of the file, which the reader finds with the methods.
fn asks_with_no_model(file: &PhpFile) -> bool {
    let is = |start: &str| file.classes.iter().any(|class| starts(&class.name, start));
    let mut calls = file.inside.members.iter().flat_map(|member| &member.asks);
    LARAVEL_ASKS.iter().any(|start| is(start))
        || is("Illuminate\\Database\\Connection")
            && calls.any(|ask| match ask {
                Ask::Call(_, name, ..) => OF_CONNECTION.contains(&name.as_str()),
                _ => false,
            })
}

/// True for a file that opens a table or asks one itself.
fn asks_a_table(file: &PhpFile) -> bool {
    let mut extends = file.decls.iter().flat_map(|decl| &decl.extends);
    let is_table = extends.any(|name| name.ends_with("Table"));
    let mut classes = file.classes.iter();
    let opens = classes.any(|class| class.used && ASKS.contains(&class.name.as_str()));
    is_table || opens || file.inside.members.iter().any(|member| calls(&member.asks))
}

/// True when a method calls one of `METHODS`, or any method of a table that
/// it gets.
fn calls(asks: &[Ask]) -> bool {
    let is_table = |at: u32| match asks.get(at as usize) {
        Some(Ask::Object(class)) => starts(class, "Cake\\ORM\\Table"),
        _ => false,
    };
    asks.iter().any(|ask| match ask {
        Ask::Call(of, name, ..) => METHODS.contains(&name.as_str()) || is_table(*of),
        _ => false,
    })
}
