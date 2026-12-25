//! The names of the Go libraries that the path of a request knows (33e,
//! "What the first release reads").

use crate::patterns::is_library;

/// A library that gives routes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub(super) enum Routes {
    Http,
    Chi,
    Gin,
    Echo,
    Mux,
}

impl Routes {
    pub(super) const ALL: [Routes; 5] = [
        Routes::Http,
        Routes::Chi,
        Routes::Gin,
        Routes::Echo,
        Routes::Mux,
    ];

    fn path(self) -> &'static str {
        match self {
            Routes::Http => "net/http",
            Routes::Chi => "github.com/go-chi/chi",
            Routes::Gin => "github.com/gin-gonic/gin",
            Routes::Echo => "github.com/labstack/echo",
            Routes::Mux => "github.com/gorilla/mux",
        }
    }

    /// The library of an import path.
    pub(super) fn of(path: &str) -> Option<Self> {
        let mut all = Self::ALL.into_iter();
        all.find(|own| is_library(path, own.path()))
    }

    /// The pattern of its entry points (05c).
    pub(super) fn pattern(self) -> &'static str {
        match self {
            Routes::Http => "net-http-route",
            Routes::Chi => "chi-route",
            Routes::Gin => "gin-route",
            Routes::Echo => "echo-route",
            Routes::Mux => "gorilla-mux-route",
        }
    }

    /// The entry of a route whose path is not a fixed text.
    pub(super) fn unreadable(self) -> &'static str {
        match self {
            Routes::Http => "net/http route patterns that the map cannot read",
            Routes::Chi => "chi route patterns that the map cannot read",
            Routes::Gin => "Gin route patterns that the map cannot read",
            Routes::Echo => "Echo route patterns that the map cannot read",
            Routes::Mux => "gorilla/mux route patterns that the map cannot read",
        }
    }

    /// True for a type of the library that holds routes.
    pub(super) fn is_router(self, ty: &str) -> bool {
        match self {
            Routes::Http => ty == "ServeMux",
            Routes::Chi | Routes::Mux => matches!(ty, "Router" | "Mux" | "Route"),
            Routes::Gin => matches!(ty, "Engine" | "RouterGroup" | "IRouter" | "IRoutes"),
            Routes::Echo => matches!(ty, "Echo" | "Group"),
        }
    }
}

pub(super) fn is_gorm(path: &str) -> bool {
    path == "gorm.io/gorm" || path == "github.com/jinzhu/gorm"
}

pub(super) const HTML: &str = "html/template";

/// The type of a variable of a library.
pub(super) fn variable(path: &str, name: &str) -> Option<&'static str> {
    (path == "net/http" && name == "DefaultServeMux").then_some("ServeMux")
}

/// The type that a function of a library makes.
pub(super) fn made_by(path: &str, name: &str) -> Option<&'static str> {
    if let Some(routes) = Routes::of(path) {
        return match (routes, name) {
            (Routes::Http, "NewServeMux") => Some("ServeMux"),
            (Routes::Http, "HandlerFunc") => Some("HandlerFunc"),
            (Routes::Http, "StripPrefix" | "TimeoutHandler" | "MaxBytesHandler") => Some("Handler"),
            (Routes::Chi, "NewRouter" | "NewMux") => Some("Mux"),
            (Routes::Gin, "New" | "Default") => Some("Engine"),
            (Routes::Echo, "New") => Some("Echo"),
            (Routes::Mux, "NewRouter") => Some("Router"),
            _ => None,
        };
    }
    match name {
        "Open" if is_gorm(path) => Some("DB"),
        "New" | "Must" | "ParseFiles" | "ParseFS" | "ParseGlob" if path == HTML => Some("Template"),
        _ => None,
    }
}

/// The type that a method of a type of a library gives.
pub(super) fn given_by(path: &str, ty: &str, name: &str) -> Option<&'static str> {
    if let Some(routes) = Routes::of(path) {
        return match (routes, ty, name) {
            (Routes::Chi, _, "With" | "Group" | "Route") => Some("Router"),
            (Routes::Gin, _, "Group" | "Use") => Some("RouterGroup"),
            (Routes::Echo, _, "Group") => Some("Group"),
            (Routes::Mux, "Route", "Subrouter") => Some("Router"),
            (Routes::Mux, "Router", "StrictSlash" | "SkipClean" | "UseEncodedPath") => {
                Some("Router")
            }
            (Routes::Mux, _, _) => Some("Route"),
            _ => None,
        };
    }
    if is_gorm(path) {
        return Some("DB");
    }
    (path == HTML && ty == "Template").then_some("Template")
}

/// The method names of a router and their words.
pub(super) fn verb(name: &str) -> Option<&'static str> {
    const VERBS: [&str; 9] = [
        "GET", "POST", "PUT", "DELETE", "PATCH", "HEAD", "OPTIONS", "CONNECT", "TRACE",
    ];
    VERBS.into_iter().find(|own| own.eq_ignore_ascii_case(name))
}

/// The libraries that the reader does not follow, with the entry of each
/// one (33e, "The limits").
pub(super) const NOT_FOLLOWED: [(&str, &str); 15] = [
    ("github.com/gofiber/fiber", "routes of Fiber"),
    (
        "github.com/julienschmidt/httprouter",
        "routes of httprouter",
    ),
    ("github.com/beego/beego", "routes of Beego"),
    ("github.com/danielgtaylor/huma", "routes of Huma"),
    ("connectrpc.com/connect", "routes of Connect"),
    (
        "github.com/grpc-ecosystem/grpc-gateway",
        "routes of gRPC-Gateway",
    ),
    ("entgo.io/ent", "tables that Go code uses through ent"),
    (
        "github.com/uptrace/bun",
        "tables that Go code uses through Bun",
    ),
    ("xorm.io/xorm", "tables that Go code uses through XORM"),
    (
        "github.com/Masterminds/squirrel",
        "tables that Go code uses through Squirrel",
    ),
    (
        "github.com/doug-martin/goqu",
        "tables that Go code uses through goqu",
    ),
    ("go.etcd.io/bbolt", "data that Go code keeps in bbolt"),
    (
        "go.mongodb.org/mongo-driver",
        "collections that Go code uses in MongoDB",
    ),
    (
        "github.com/knadh/goyesql",
        "tables of the SQL files that Go code reads with goyesql",
    ),
    (
        "maragu.dev/gomponents",
        "pages that Go code makes with gomponents",
    ),
];
