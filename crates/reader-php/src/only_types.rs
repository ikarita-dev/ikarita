//! The files of CakePHP that only name a type of its database code (33i):
//! an entity, a rule, the type of a query. Such a file asks no table.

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

/// True for a file that opens a table or asks one itself.
pub(crate) fn asks_a_table(file: &PhpFile) -> bool {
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
