//! The files whose routers a route passes, and what the list of the
//! addresses can miss (33e, D875).

use ikarita_model::RouteGap;

use super::*;

/// D875: a change of a file that makes a router, or puts one in another
/// one, can change the address.
#[test]
fn a_route_names_the_files_of_its_routers() {
    let main = r#"package main

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

func main() {
	r := chi.NewRouter()
	r.Get("/health", health)
	api(r)
	http.ListenAndServe(":80", r)
}
"#;
    let api = r#"package main

import "github.com/go-chi/chi/v5"

func api(r chi.Router) {
	r.Route("/api", books)
	r.Mount("/admin", admin())
}
"#;
    let books = r#"package main

import "github.com/go-chi/chi/v5"

func books(r chi.Router) { r.Get("/books", list) }
"#;
    let admin = r#"package main

import "github.com/go-chi/chi/v5"

func admin() chi.Router {
	r := chi.NewRouter()
	r.Get("/users", users)
	return r
}
"#;
    let files = [
        ("main.go", main),
        ("api.go", api),
        ("books.go", books),
        ("admin.go", admin),
    ];
    let (facts, _) = facts(&files);
    let mut found: Vec<String> = facts
        .starts
        .iter()
        .map(|own| format!("{} {} {:?}", own.label, own.way_in, own.through))
        .collect();
    found.sort();
    assert_eq!(
        found,
        [
            r#"GET /admin/users main.go ["api.go"]"#,
            r#"GET /api/books main.go ["api.go"]"#,
            "GET /health main.go []",
        ]
    );
}

#[test]
fn the_list_says_what_it_can_miss() {
    let text = |uses: &str, more: &str| {
        let text = format!(
            r#"package main

import (
	"net/http"

	"github.com/go-chi/chi/v5"
	{more}
)

func main() {{
	r := chi.NewRouter()
	{uses}
	r.Get("/books", list)
	http.ListenAndServe(":80", r)
}}
"#
        );
        let (found, packages) = facts(&[("main.go", text.as_str())]);
        let mut all = not_followed(&found, &packages, &[("go-module:shop", "main.go")]);
        assert_eq!(all.len(), 1);
        all.remove(0)
    };
    let plain = text("", "");
    assert_eq!(plain.gaps, []);
    let plain = plain.text;
    assert!(!plain.contains("middleware"), "{plain}");
    let all = text("r.Use(auth)", r#""github.com/julienschmidt/httprouter""#);
    let routers = vec!["httprouter".to_owned()];
    assert_eq!(all.gaps, [RouteGap::Libraries(routers)]);
    let all = all.text;
    assert!(
        all.contains("through the middleware of a router, "),
        "{all}"
    );
    assert!(
        all.ends_with(
            " The map does not read the routes of httprouter: many addresses can be missing."
        ),
        "{all}"
    );
    let none = facts(&[("main.go", "package main\n\nfunc main() {}\n")]);
    assert_eq!(none.0.can_miss, None);
}

fn not_followed(
    found: &RequestFacts,
    packages: &[ReadPackage],
    modules: &[(&str, &str)],
) -> Vec<NotFollowed> {
    let files = modules.iter().map(|(name, file)| {
        let files = BTreeSet::from([(*file).to_owned()]);
        (StableName::from_text(name), files)
    });
    found.not_followed(packages, files)
}

/// `more are not read` must not be at an app whose routes are all read.
#[test]
fn the_library_of_one_module_says_nothing_about_another_module() {
    let app = |more: &str| {
        format!(
            "package main\n\nimport (\n\t\"net/http\"\n\t{more}\n)\n\nfunc main() {{\n\thttp.HandleFunc(\"/a\", list)\n}}\n\nfunc list(w http.ResponseWriter, r *http.Request) {{}}\n"
        )
    };
    let (shop, tool) = (app(r#""connectrpc.com/connect""#), app(""));
    let (found, packages) = facts(&[("main.go", &shop), ("tool/main.go", &tool)]);
    let modules = [
        ("go-module:shop", "main.go"),
        ("go-module:tool", "tool/main.go"),
    ];
    let all = not_followed(&found, &packages, &modules);
    let gaps: Vec<bool> = all.iter().map(|own| !own.gaps.is_empty()).collect();
    assert_eq!(gaps, [true, false]);
}

/// A router type of the app around the one of a library: the reader does not
/// read its routes, and says so.
#[test]
fn a_router_type_of_the_app_is_a_gap() {
    let web = r#"package web

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

type Router struct {
	inner chi.Router
	prefix string
}

func (r *Router) Get(path string, handlers ...any) {}

type Shelf struct{ books map[string]string }

func (s *Shelf) Get(name string, or string) string { return "" }

func health(w http.ResponseWriter, r *http.Request) {}
"#;
    let routes = r#"package main

import (
	"net/http"

	"github.com/go-chi/chi/v5"
	"example.com/app/web"
)

func add(m *web.Router) {
	m.Get("/orders", orders)
}

func orders(w http.ResponseWriter, r *http.Request) {}

func main() {
	r := chi.NewRouter()
	r.Get("/health", orders)
	http.ListenAndServe(":80", r)
}
"#;
    let other = r#"package main

import "example.com/app/web"

func find(s *web.Shelf) string { return s.Get("/orders", "none") }
"#;
    let files = [("web/web.go", web), ("main.go", routes), ("find.go", other)];
    let (facts, packages) = facts(&files);
    assert_eq!(facts.unread, ["main.go"]);
    let mut entries = facts.entries.iter();
    assert!(entries.any(|own| own.text == "Go routes on a router type of the app"));
    let all = not_followed(&facts, &packages, &[("go-module:.", "main.go")]);
    assert_eq!(all[0].gaps, [RouteGap::Call]);
}

/// The server that only a test starts is no address of the app.
#[test]
fn a_package_that_only_helps_the_tests_has_no_route() {
    let fixture = r#"package servertest

import (
	"net/http"
	"testing"
)

func Start(t *testing.T) *http.ServeMux {
	mux := http.NewServeMux()
	mux.HandleFunc("/feed", feed)
	return mux
}

func feed(w http.ResponseWriter, r *http.Request) {}
"#;
    let main = r#"package main

import "net/http"

func main() {
	http.HandleFunc("/health", health)
	http.ListenAndServe(":80", nil)
}

func health(w http.ResponseWriter, r *http.Request) {}
"#;
    let own = [("servertest/fixture.go", fixture), ("main.go", main)];
    let (own, _) = facts(&own);
    let labels: Vec<&str> = own.starts.iter().map(|own| own.label.as_str()).collect();
    assert_eq!(labels, ["ANY /health"]);
    assert_eq!(own.helpers.len(), 1);
    // The app itself uses it: it is a part of the app.
    let used = main.replace(
        "import \"net/http\"",
        "import (\n\t\"net/http\"\n\t\"example.com/app/servertest\"\n)",
    );
    let own = [
        ("servertest/fixture.go", fixture),
        ("main.go", used.as_str()),
    ];
    let (own, _) = facts(&own);
    assert_eq!((own.starts.len(), own.helpers.len()), (2, 0));
    // A program that measures itself is no helper of the tests.
    let own = main.replace(
        "import \"net/http\"",
        "import (\n\t\"net/http\"\n\t\"testing\"\n)",
    );
    let (own, _) = facts(&[("main.go", own.as_str())]);
    assert_eq!((own.starts.len(), own.helpers.len()), (1, 0));
}
