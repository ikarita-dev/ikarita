//! The function that answers a route.

use super::*;

#[test]
fn the_function_that_answers() {
    let text = r#"package main

import "net/http"

type page struct{}

func (page) ServeHTTP(w http.ResponseWriter, r *http.Request) {}

type app struct{}

func (a *app) list(w http.ResponseWriter, r *http.Request) {}

func (a *app) made() http.HandlerFunc { return func(w http.ResponseWriter, r *http.Request) {} }

func (a *app) madePage() http.Handler { return page{} }

func (a *app) user(next http.Handler) http.Handler { return next }

func wrap(fn func() error) http.HandlerFunc { return nil }

func main() {
	a := &app{}
	http.HandleFunc("/list", a.list)
	http.Handle("/made", a.made())
	http.Handle("/page", page{})
	http.Handle("/made-page", a.madePage())
	http.Handle("/user", a.user(http.HandlerFunc(a.list)))
	http.Handle("/user-page", a.user(&page{}))
	http.Handle("/library", http.TimeoutHandler(a.user(a.made()), 3, "late"))
	http.HandleFunc("/closure", func(w http.ResponseWriter, r *http.Request) {})
	http.HandleFunc("/wrap", wrap(func() error { return nil }))
	http.Handle("/files", http.FileServer(http.Dir("web")))
	for _, own := range []struct {
		path string
		h    http.HandlerFunc
	}{{"/row", a.list}} {
		http.HandleFunc(own.path, own.h)
	}
}
"#;
    assert_eq!(
        answers(&[("main.go", text)]),
        [
            "ANY /closure -> closure at line 30",
            "ANY /files -> ?",
            "ANY /library -> app.made",
            "ANY /list -> app.list",
            "ANY /made -> app.made",
            "ANY /made-page -> page.ServeHTTP",
            "ANY /page -> page.ServeHTTP",
            "ANY /row -> app.list",
            "ANY /user -> app.list",
            "ANY /user-page -> page.ServeHTTP",
            "ANY /wrap -> closure at line 31",
        ]
    );
    let steps = steps(&[("main.go", text)]);
    assert!(
        steps.contains(&"app.list > app.user".to_owned()),
        "{steps:?}"
    );
}
