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
