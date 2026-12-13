use ikarita_model::Budget;

use super::*;
use crate::patterns::{lines, unit_of};

fn find(text: &str) -> Vec<String> {
    lines(&ChiRoute.find(&unit_of(&[("r.go", text)]), &mut Budget::default()))
}

#[test]
fn the_example_of_the_spec() {
    let text = r#"package api

import "github.com/go-chi/chi/v5"

func Router(svc *Service) chi.Router {
	r := chi.NewRouter()
	r.Get("/products", svc.list)
	r.Route("/orders", func(r chi.Router) {
		r.Post("/", svc.create)
		r.With(auth).Get("/{id}", svc.show)
		r.Method("delete", "/{id}", svc.cancel)
	})
	r.Group(func(r chi.Router) { r.Handle("/metrics", metrics) })
	r.Mount("/admin", adminRouter())
	return r
}
"#;
    assert_eq!(
        find(text),
        [
            "ANY /metrics r.go:13",
            "DELETE /orders/{id} r.go:11",
            "GET /orders/{id} r.go:10",
            "GET /products r.go:7",
            "POST /orders r.go:9",
        ]
    );
}

#[test]
fn each_method_prefixes_and_what_cannot_be_read() {
    let text = r#"package api

import (
	"net/http"

	"github.com/go-chi/chi"
)

func adminRouter() *chi.Mux {
	m := chi.NewMux()
	m.Trace("/t", h)
	m.MethodFunc("patch", "/p", h)
	m.HandleFunc("PUT /u", h)
	return m
}

// The receiver of Route is a call, not a known value: only the prefix of
// Mount is joined.
func routes(r chi.Router, prefix string) {
	r.Mount("/v1/", chi.NewRouter().Route("/shop", func(s chi.Router) {
		s.Options("/", h)
		s.Connect("x", h)
		s.Head(path, h)
	}))
	r.Route(prefix, func(r chi.Router) { r.Put("/in", h) })
	r.Method(method, "/m", h)
	r.Mount("/admin", adminRouter())
	http.Handle("/n", h)
}
"#;
    assert_eq!(
        find(text),
        [
            "OPTIONS /v1 r.go:21",
            "PATCH /p r.go:12",
            "PUT /in r.go:25",
            "PUT /u r.go:13",
            "TRACE /t r.go:11",
            "! chi route patterns that the map cannot read r.go:22",
            "! chi route patterns that the map cannot read r.go:23",
            "! chi route patterns that the map cannot read r.go:25",
            "! chi route patterns that the map cannot read r.go:26",
        ]
    );
}

#[test]
fn a_long_prefix_over_many_routes_stops_at_the_budget() {
    let prefix = "p".repeat(1 << 20);
    let routes: String = (0..2000).map(|_| "\t\tr.Get(\"/x\", h)\n").collect();
    let text = format!(
        "package api\n\nimport \"github.com/go-chi/chi/v5\"\n\nfunc f(r chi.Router) {{\n\tr.Route(\"/{prefix}\", func(r chi.Router) {{\n{routes}\t}})\n}}\n"
    );
    let unit = unit_of(&[("r.go", &text)]);
    let started = std::time::Instant::now();
    let found = ChiRoute.find(&unit, &mut Budget::default());
    assert!(started.elapsed() < std::time::Duration::from_secs(20));
    assert!(found.items.len() < 20);
}

#[test]
fn the_pattern_stops_at_its_budget() {
    let text = "package a\n\nimport \"github.com/go-chi/chi/v5\"\n\nfunc f(r chi.Router) {\n\tr.Get(\"/a\", h)\n\tr.Get(\"/b\", h)\n}\n";
    let mut budget = Budget::new(1, 100, 100);
    let found = ChiRoute.find(&unit_of(&[("a.go", text)]), &mut budget);
    assert_eq!(found.items.len(), 1);
    assert!(budget.is_spent());
}
