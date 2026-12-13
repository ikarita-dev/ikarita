//! The tags of a Go package (05b, "Tags"): the one fixed list of module
//! path families of important third-party Go modules, and their tags.

/// Each module path family and its tag, in the order of 05b. A new entry
/// comes with a change of an example repository (D77).
const TAGS: &[(&str, &str)] = &[
    ("github.com/go-chi/chi", "chi"),
    ("github.com/gin-gonic/gin", "gin"),
    ("github.com/labstack/echo", "echo"),
    ("github.com/gofiber/fiber", "fiber"),
    ("github.com/gorilla/mux", "gorilla/mux"),
    ("github.com/julienschmidt/httprouter", "httprouter"),
    ("github.com/spf13/cobra", "cobra"),
    ("github.com/urfave/cli", "urfave/cli"),
    ("github.com/alecthomas/kong", "kong"),
    ("github.com/charmbracelet/bubbletea", "bubbletea"),
    ("github.com/jackc/pgx", "pgx"),
    ("github.com/lib/pq", "pq"),
    ("github.com/go-sql-driver/mysql", "mysql"),
    ("github.com/mattn/go-sqlite3", "go-sqlite3"),
    ("modernc.org/sqlite", "sqlite"),
    ("github.com/redis/go-redis", "go-redis"),
    ("go.mongodb.org/mongo-driver", "mongo-driver"),
    ("gorm.io/gorm", "gorm"),
    ("github.com/jmoiron/sqlx", "sqlx"),
    ("entgo.io/ent", "ent"),
    ("github.com/uptrace/bun", "bun"),
    (
        "github.com/modelcontextprotocol/go-sdk",
        "modelcontextprotocol/go-sdk",
    ),
    ("github.com/mark3labs/mcp-go", "mcp-go"),
    (
        "github.com/universal-tool-calling-protocol/go-utcp",
        "go-utcp",
    ),
    ("google.golang.org/grpc", "grpc"),
];

/// The family of chi, which also turns on the chi entry of 05c.
pub(crate) const CHI: &str = "github.com/go-chi/chi";

/// The family of cobra, which also turns on the cobra entry of 05c.
pub(crate) const COBRA: &str = "github.com/spf13/cobra";

/// True when the import path is the family, or starts with it and `/`.
pub(crate) fn is_in_family(path: &str, family: &str) -> bool {
    path.strip_prefix(family)
        .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

/// The tag of an import path, when its family is in the list.
pub(crate) fn tag_of(path: &str) -> Option<&'static str> {
    TAGS.iter()
        .find(|(family, _)| is_in_family(path, family))
        .map(|(_, tag)| *tag)
}

#[cfg(test)]
mod tests;
