//! The paths of a database library that ask it (33i). A file that has only
//! other ones, such as `sqlx::Error` or `diesel::sql_types`, names a type: it
//! asks nothing.

/// Names that open a database, in each library.
const OPENS: [&str; 6] = [
    "begin",
    "connect",
    "connect_lazy",
    "connect_with",
    "establish",
    "migrate",
];

/// The names of each library that ask a table, open the database or run its
/// SQL. A pool or a connection alone goes through a file to the code that
/// asks.
fn names(package: &str) -> Option<&'static [&'static str]> {
    Some(match package {
        "sqlx" => &[
            "AnyConnectOptions",
            "AssertSqlSafe",
            "MySqlConnectOptions",
            "MySqlPoolOptions",
            "PgConnectOptions",
            "PgListener",
            "PgPoolOptions",
            "PoolOptions",
            "QueryBuilder",
            "SqliteConnectOptions",
            "SqlitePoolOptions",
            "query",
            "query_as",
            "query_as_with",
            "query_file",
            "query_file_as",
            "query_file_scalar",
            "query_scalar",
            "query_scalar_with",
            "query_with",
            "raw_sql",
        ],
        "diesel" => &[
            "QueryDsl",
            "RunQueryDsl",
            "copy_from",
            "delete",
            "insert_into",
            "insert_or_ignore_into",
            "replace_into",
            "select",
            "sql_query",
            "update",
        ],
        "diesel-async" => &["LoadQuery", "RunQueryDsl", "SimpleAsyncConnection"],
        "rusqlite" => &[
            "Connection",
            "OpenFlags",
            "Statement",
            "named_params",
            "params",
        ],
        "sea-orm" => &[
            "ActiveModelTrait",
            "ConnectOptions",
            "Delete",
            "EntityTrait",
            "Insert",
            "ModelTrait",
            "PaginatorTrait",
            "QueryFilter",
            "QuerySelect",
            "Select",
            "Statement",
            "TransactionTrait",
            "Update",
            // An entity stands for its table, and its prelude has the queries.
            "prelude",
        ],
        "tokio-postgres" => &["Client", "Config", "NoTls", "Statement"],
        _ => return None,
    })
}

/// True when a path of a file asks the database or opens it. `path` has the
/// names after the one of the library. `is_async` is true in a crate that
/// runs the queries of `diesel` with `diesel-async`: there the prelude alone
/// runs none. Each path of a library that this file does not know asks, but
/// not its error.
pub(crate) fn asks(package: &str, path: &[String], is_async: bool) -> bool {
    let Some(names) = names(package) else {
        // The error of any library is a type: `redis::RedisError`.
        return !path
            .iter()
            .any(|name| name == "error" || name.ends_with("Error"));
    };
    let is_prelude = package == "diesel" && path.last().is_some_and(|name| name == "prelude");
    let mut path = path.iter().map(String::as_str);
    is_prelude && !is_async || path.any(|name| names.contains(&name) || OPENS.contains(&name))
}

#[cfg(test)]
mod tests {
    use super::asks;

    fn is_asked(package: &str, path: &str) -> bool {
        let path: Vec<String> = path.split("::").map(str::to_owned).collect();
        asks(package, &path, true)
    }

    #[test]
    fn a_type_of_a_database_library_asks_nothing() {
        for (package, path) in [
            ("sqlx", "Error"),
            ("sqlx", "error::DatabaseError"),
            ("sqlx", "PgPool"),
            ("sqlx", "types::Json"),
            ("diesel", "result::Error"),
            ("diesel", "sql_types::Integer"),
            ("diesel", "prelude"),
            ("rusqlite", "Error::QueryReturnedNoRows"),
            ("sea-orm", "sea_query::ColumnType"),
            ("redis", "RedisError"),
            ("lapin", "Error"),
        ] {
            assert!(!is_asked(package, path), "{package} {path}");
        }
    }

    #[test]
    fn a_query_or_an_open_connection_asks() {
        for (package, path) in [
            ("sqlx", "query_as"),
            ("sqlx", "postgres::PgPoolOptions"),
            ("sqlx", "PgPool::connect"),
            ("sqlx", "migrate"),
            ("diesel", "insert_into"),
            ("diesel", "prelude::RunQueryDsl"),
            ("diesel-async", "RunQueryDsl"),
            ("rusqlite", "Connection"),
            ("sea-orm", "EntityTrait"),
            // A library that this file does not know.
            ("redis", "Client"),
        ] {
            assert!(is_asked(package, path), "{package} {path}");
        }
        // Without `diesel-async`, the prelude has the calls that run a query.
        assert!(asks("diesel", &["prelude".to_owned()], false));
    }
}
