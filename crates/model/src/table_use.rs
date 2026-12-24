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
