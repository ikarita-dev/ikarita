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
    /// None when the reader does not read them: code of a framework makes
    /// the table.
    pub columns: Option<TableColumns>,
    /// None when no SQL text makes the table.
    pub relations: Option<TableRelations>,
}

impl TableMade {
    /// True for a table that only joins two others: it has the key of each one
    /// and nothing more (33m).
    #[must_use]
    pub fn is_between(&self) -> bool {
        let (Some(columns), Some(relations)) = (&self.columns, &self.relations) else {
            return false;
        };
        let names = columns.list.iter().map(|own| own.name.as_str());
        let (keys, others): (Vec<&str>, Vec<&str>) = names
            .filter(|name| *name != "id")
            .partition(|name| name.ends_with("_id"));
        let is_pair = match relations.to.len() {
            2 => true,
            // A table with itself: the two keys say which side each one is.
            1 => keys
                .iter()
                .all(|name| name.starts_with("from_") || name.starts_with("to_")),
            _ => false,
        };
        !columns.is_open && others.is_empty() && keys.len() == 2 && is_pair
    }

    /// The nearest folder of the place that makes the table whose name is the
    /// start of its name: `api/` for `api_check` in `hc/api/models.py`.
    #[must_use]
    pub fn home(&self) -> Option<&str> {
        let mut path = self.places.first()?.path.as_str();
        while let Some((folder, _)) = path.rsplit_once('/') {
            let last = folder.rsplit('/').next().unwrap_or(folder);
            let rest = self.table.strip_prefix(last);
            if rest.is_some_and(|rest| rest.starts_with('_')) {
                return Some(folder);
            }
            path = folder;
        }
        None
    }
}

/// The tables that a foreign key joins with this one (36c).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableRelations {
    /// The tables that this one points to; its own name when it points to
    /// itself.
    pub to: Vec<String>,
    /// The other tables that point to this one.
    pub from: Vec<String>,
    /// True when a key cannot be read with certainty: no list has it.
    pub is_open: bool,
}

/// The columns that a table has now, after each migration (36b).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableColumns {
    /// The table as the code writes it, with its schema and its quotes.
    pub table: String,
    pub list: Vec<TableColumn>,
    /// True when a statement cannot be read: the list can be incomplete.
    pub is_open: bool,
}

/// One column.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableColumn {
    pub name: String,
    /// The name with its quotes, as the code writes it.
    pub written: String,
    /// The type, empty when the code writes none.
    pub kind: String,
}

impl TableColumns {
    /// The query that a person copies: one `SELECT`, with each name as the
    /// migration writes it. A name with no quotes there needs none here, and
    /// quotes would make another name of `userId` in PostgreSQL. None when no
    /// column is known, or when a name has a sign that can end the query.
    #[must_use]
    pub fn query(&self) -> Option<String> {
        let is_plain = |name: &str| {
            let is_plain = |c: char| c.is_alphanumeric() || " _$.-\"`[]".contains(c);
            name.chars().all(is_plain) && !name.contains("--")
        };
        let written = self.list.iter().map(|own| own.written.as_str());
        if !written.clone().chain([self.table.as_str()]).all(is_plain) {
            return None;
        }
        let names: Vec<String> = written.map(quoted_for_sqlite).collect();
        let (names, table) = (names.join(", "), &self.table);
        (!names.is_empty()).then(|| format!("SELECT {names}\nFROM {table}\nLIMIT 20;"))
    }
}

/// What the author wrote about a table.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TableWords {
    pub text: String,
    pub place: Place,
    /// True for `COMMENT ON TABLE`, false for a comment directly above the
    /// statement.
    pub in_database: bool,
    /// True for the docstring of the class that makes the table: its first
    /// sentence.
    pub in_class: bool,
}

/// SQLite lets a table have these names with no quotes, and gives them
/// another meaning in a query: the date of today, not the column.
fn quoted_for_sqlite(name: &str) -> String {
    let own = ["cast", "current_date", "current_time", "current_timestamp"];
    if own.iter().any(|own| name.eq_ignore_ascii_case(own)) {
        format!("\"{name}\"")
    } else {
        name.to_owned()
    }
}

/// How many exported functions of a file reach another file (33g).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct FunctionsTo {
    pub from: String,
    pub to: String,
    pub count: usize,
}

#[cfg(test)]
mod tests {
    use super::{TableColumn, TableColumns, TableMade, TableRelations};

    fn made(columns: &[&str], to: &[&str]) -> TableMade {
        let column = |name: &&str| TableColumn {
            name: (*name).to_owned(),
            written: (*name).to_owned(),
            kind: String::new(),
        };
        TableMade {
            table: "doc_tags".to_owned(),
            places: Vec::new(),
            was: None,
            words: None,
            columns: Some(TableColumns {
                table: "doc_tags".to_owned(),
                list: columns.iter().map(column).collect(),
                is_open: false,
            }),
            relations: Some(TableRelations {
                to: to.iter().map(|own| (*own).to_owned()).collect(),
                ..TableRelations::default()
            }),
        }
    }

    #[test]
    fn a_table_with_two_keys_and_nothing_more_joins_two_others() {
        assert!(made(&["id", "doc_id", "tag_id"], &["doc", "tag"]).is_between());
        assert!(made(&["from_doc_id", "to_doc_id"], &["doc"]).is_between());
        for (columns, to) in [
            (&["id", "doc_id", "tag_id", "made"][..], &["doc", "tag"][..]),
            (&["doc_id"], &["doc"]),
            // `object_id` is the key of no table.
            (&["doc_id", "object_id"], &["doc"]),
        ] {
            assert!(!made(columns, to).is_between(), "{columns:?}");
        }
        let mut open = made(&["doc_id", "tag_id"], &["doc", "tag"]);
        open.columns.as_mut().expect("columns").is_open = true;
        assert!(!open.is_between());
    }
}
