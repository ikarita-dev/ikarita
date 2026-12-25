//! The use of a table by the code (33d, "The data"): which function reads
//! or writes which table, for the data of a request.

use crate::map::Place;
use crate::request_path::Stop;

/// What the code can do with the rows of a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TableAccess {
    Read,
    Write,
}

/// A query whose table the code does not name: a person must know that the
/// tables of a request can miss one (35a).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OpenQuery {
    pub from: Stop,
    pub place: Place,
}

/// The lines of a function, for the place of what it does (35a).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct FunctionLines {
    pub at: Stop,
    /// The name for a person: `BooksController::lend`.
    pub name: String,
    pub first: u32,
    pub last: u32,
}

/// The table of a model of a framework (33f): the class of this file has the
/// rows of the table. It does not say that a request uses the table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModelTable {
    pub path: String,
    pub table: String,
}

/// One table that a function can read or write.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableFact {
    /// The function with the SQL text.
    pub from: Stop,
    /// The name as `CREATE TABLE` writes it.
    pub table: String,
    pub access: TableAccess,
    /// False for a name that no `CREATE TABLE` of the repository has.
    pub sure: bool,
    /// The SQL text.
    pub place: Place,
}

/// Where the code makes a table (36b), for a person who does not know its
/// name.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableMade {
    pub table: String,
    /// The statements that make the table that exists now. More than one
    /// when the code does not say which one runs: a person sees each.
    pub places: Vec<Place>,
    /// The name in these statements, when a later one gave the table its
    /// name of now.
    pub was: Option<String>,
    pub words: Option<TableWords>,
}

/// What the author wrote about a table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableWords {
    pub text: String,
    pub place: Place,
    /// True for `COMMENT ON TABLE`, false for a comment directly above the
    /// statement.
    pub in_database: bool,
}
