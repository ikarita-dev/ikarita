//! The names of Rust, axum and the common libraries that say how a value
//! passes (33d, "How a call is followed"). None of them is a name of an
//! app.

/// The types that only hold a value: a value of `Arc<Store>` is a `Store`.
/// The value is the last type argument.
const HOLDERS: [&str; 38] = [
    "Arc",
    "Rc",
    "Box",
    "Pin",
    "Cow",
    "Weak",
    "Option",
    "Vec",
    "VecDeque",
    "Mutex",
    "RwLock",
    "RefCell",
    "Cell",
    "OnceCell",
    "OnceLock",
    "LazyLock",
    "Lazy",
    "MutexGuard",
    "Ref",
    "RefMut",
    "HashMap",
    "BTreeMap",
    "HashSet",
    "BTreeSet",
    "State",
    "Extension",
    "Json",
    "Form",
    "Path",
    "Query",
    "Html",
    "ValidatedForm",
    "Valid",
    "ArcSwap",
    "Data",
    "Next",
    "IndexMap",
    "Reverse",
];

/// True for a type that only holds a value.
pub(super) fn is_holder(name: &str) -> bool {
    HOLDERS.contains(&name)
}

/// The methods that give the value that they get, or a value inside it.
const SAME: [&str; 60] = [
    "clone",
    "cloned",
    "copied",
    "as_ref",
    "as_mut",
    "as_deref",
    "as_deref_mut",
    "borrow",
    "borrow_mut",
    "to_owned",
    "unwrap",
    "expect",
    "unwrap_or",
    "unwrap_or_else",
    "unwrap_or_default",
    "ok_or",
    "ok_or_else",
    "ok",
    "map_err",
    "or_else",
    "or",
    "context",
    "with_context",
    "lock",
    "read",
    "write",
    "try_lock",
    "iter",
    "iter_mut",
    "into_iter",
    "values",
    "into_values",
    "collect",
    "filter",
    "find",
    "inspect",
    "inspect_err",
    "take",
    "first",
    "last",
    "next",
    "peek",
    "get_mut",
    "rev",
    "skip",
    "chain",
    "get_or_init",
    "into_inner",
    "load",
    "to_vec",
    "as_slice",
    "deref",
    "boxed",
    "instrument",
    "in_current_span",
    "transpose",
    "flatten",
    "pop",
    "min_by_key",
    "max_by_key",
];

/// True for a method that gives the same value. An app can have a method
/// with this name: the follower asks the type first.
pub(super) fn is_same_method(name: &str) -> bool {
    SAME.contains(&name)
}

/// The methods whose closure gets the value, or a value inside it.
pub(super) const ELEMENT: [&str; 26] = [
    "map",
    "and_then",
    "then",
    "for_each",
    "filter",
    "filter_map",
    "flat_map",
    "find",
    "find_map",
    "any",
    "all",
    "inspect",
    "position",
    "is_some_and",
    "is_ok_and",
    "map_or",
    "map_or_else",
    "sort_by_key",
    "min_by_key",
    "max_by_key",
    "partition",
    "take_while",
    "skip_while",
    "retain",
    "group_by",
    "try_for_each",
];

/// The methods whose value is the value of their closure.
pub(super) const MAPS: [&str; 6] = [
    "map",
    "and_then",
    "then",
    "filter_map",
    "flat_map",
    "find_map",
];

/// The methods whose text a person reads.
pub(super) const MESSAGE_METHODS: [&str; 5] = [
    "expect",
    "context",
    "with_context",
    "wrap_err",
    "wrap_err_with",
];

/// True for a call or a pattern that only holds its first argument:
/// `Some(x)`, `Json(x)`, `Arc::new(x)`.
pub(super) fn is_same_call(names: &[String]) -> bool {
    match names {
        [.., holder, last] if ["new", "pin", "from"].contains(&last.as_str()) => is_holder(holder),
        [.., last] => ["Some", "Ok"].contains(&last.as_str()) || is_holder(last),
        [] => false,
    }
}

/// The method names of a method router and their words (04d).
const VERBS: [(&str, &str); 10] = [
    ("get", "GET"),
    ("post", "POST"),
    ("put", "PUT"),
    ("delete", "DELETE"),
    ("patch", "PATCH"),
    ("head", "HEAD"),
    ("options", "OPTIONS"),
    ("trace", "TRACE"),
    ("connect", "CONNECT"),
    ("any", "ANY"),
];

/// The word of a method of a method router.
pub(super) fn verb(name: &str) -> Option<&'static str> {
    let mut verbs = VERBS.iter();
    verbs.find(|(own, _)| *own == name).map(|(_, word)| *word)
}

/// The methods of a router that the reader follows. `route_with_tsr` of
/// axum-extra is `route`; the path with, or without, the last `/` only sends
/// the browser to it.
pub(super) const ROUTER: [&str; 6] = [
    "route",
    "route_with_tsr",
    "nest",
    "nest_service",
    "merge",
    "fallback",
];

/// The libraries that get the text of a query.
pub(super) const SQL_LIBRARIES: [&str; 11] = [
    "deadpool-postgres",
    "duckdb",
    "libsql",
    "mysql",
    "mysql_async",
    "postgres",
    "rusqlite",
    "sqlx",
    "sqlx-core",
    "tokio-postgres",
    "tokio-rusqlite",
];

/// The libraries that write the text of a query for the code.
pub(super) const BUILDERS: [&str; 8] = [
    "diesel",
    "mongodb",
    "ormlite",
    "rbatis",
    "sea-orm",
    "sea-query",
    "sql-builder",
    "welds",
];

/// The functions of `SQL_LIBRARIES` whose first argument is the text.
pub(super) const QUERY_CALLS: [&str; 8] = [
    "query",
    "query_as",
    "query_as_with",
    "query_scalar",
    "query_scalar_with",
    "query_with",
    "raw_sql",
    "sql_query",
];

/// The functions of `BUILDERS` that start a query.
pub(super) const ENTITY_CALLS: [&str; 20] = [
    "delete",
    "delete_from",
    "select_from",
    "delete_by_id",
    "delete_many",
    "find",
    "find_by_id",
    "find_by_statement",
    "find_related",
    "insert",
    "insert_into",
    "insert_many",
    "insert_or_ignore_into",
    "replace_into",
    "select",
    "update",
    "update_many",
    "update_table",
    "into_table",
    "from_table",
];

/// True for a method of a connection whose first argument is the text of a
/// query. `execute(&pool)` of sqlx has one argument, and it is no text.
pub(super) fn is_query_method(name: &str, args: usize) -> bool {
    match name {
        "prepare" | "prepare_cached" | "execute_batch" | "batch_execute" => args == 1,
        "query_row" | "query_one" | "query_opt" | "query" | "execute" => args > 1,
        _ => false,
    }
}

/// The methods that axum calls for a parameter of a handler.
pub(super) const EXTRACTORS: [&str; 2] = ["from_request_parts", "from_request"];
