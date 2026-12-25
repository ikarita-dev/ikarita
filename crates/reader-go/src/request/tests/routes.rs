//! The routes, their prefixes and the functions that answer them.

use super::*;

#[test]
fn chi_with_its_groups_and_its_mounts() {
    let text = r#"package api

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

func Router(svc *Service) chi.Router {
	r := chi.NewRouter()
	r.Get("/products", svc.list)
	r.Route("/orders", func(r chi.Router) {
		r.Post("/", svc.create)
		r.With(auth).Get("/{id}", svc.show)
		r.Method("delete", "/{id}", svc.cancel)
	})
	r.Group(func(r chi.Router) { r.Handle("/metrics", metrics) })
	r.Mount("/admin/", adminRouter())
	r.Mount("/debug", profiler())
	return r
}

func adminRouter() *chi.Mux {
	m := chi.NewMux()
	m.Trace("/t", h)
	m.MethodFunc("patch", "/p", h)
	m.HandleFunc("PUT /u", h)
	return m
}

func main() { http.ListenAndServe(":80", Router(nil)) }
"#;
    assert_eq!(
        routes(&[("r.go", text)]),
        [
            "ANY /debug/* r.go:19",
            "ANY /metrics r.go:17",
            "DELETE /orders/{id} r.go:15",
            "GET /orders/{id} r.go:14",
            "GET /products r.go:11",
            "PATCH /admin/p r.go:26",
            "POST /orders r.go:13",
            "PUT /admin/u r.go:27",
            "TRACE /admin/t r.go:25",
        ]
    );
}

#[test]
fn a_prefix_that_is_not_fixed_is_a_hole_and_no_wrong_path() {
    let text = r#"package api

import "github.com/go-chi/chi"

func routes(r chi.Router, prefix string) {
	r.Mount("/v1/", chi.NewRouter().Route("/shop", func(s chi.Router) {
		s.Options("/", h)
		s.Connect("x", h)
		s.Head(path, h)
	}))
	r.Route(prefix, func(r chi.Router) { r.Put("/in", h) })
	r.Method(method, "/m", h)
}
"#;
    assert_eq!(
        routes(&[("r.go", text)]),
        [
            "OPTIONS /v1/shop r.go:7",
            "PUT /…/in r.go:11",
            "! chi route patterns that the map cannot read r.go:11",
            "! chi route patterns that the map cannot read r.go:12",
            "! chi route patterns that the map cannot read r.go:8",
            "! chi route patterns that the map cannot read r.go:9",
        ]
    );
}

#[test]
fn each_mux_of_net_http() {
    let a = r#"package api

import web "net/http"

type server struct{ mux *web.ServeMux }

func newMux() *web.ServeMux { return web.NewServeMux() }

func routes(s *server) {
	m1 := web.NewServeMux()
	m2 := &web.ServeMux{}
	var m3 = new(web.ServeMux)
	m4 := newMux()
	m1.HandleFunc("get /a", nil)
	m2.Handle("POST  /b", nil)
	m3.Handle("\t/c", nil)
	m4.HandleFunc(`DELETE /d/{id}`, nil)
	s.mux.Handle("/e", nil)
	web.DefaultServeMux.Handle("/f", nil)
	web.Handle(pattern, nil)
	web.Handle("nopath", nil)
	unknown.HandleFunc("/h", nil)
	shared.HandleFunc("example.com/i", nil)
}
"#;
    let b = "package api\n\nimport \"net/http\"\n\nvar shared = http.NewServeMux()\n";
    assert_eq!(
        routes(&[("api/a.go", a), ("api/b.go", b)]),
        [
            "ANY /c api/a.go:16",
            "ANY /e api/a.go:18",
            "ANY /f api/a.go:19",
            "ANY example.com/i api/a.go:23",
            "DELETE /d/{id} api/a.go:17",
            "POST /b api/a.go:15",
            "get /a api/a.go:14",
            "! net/http route patterns that the map cannot read api/a.go:20",
            "! net/http route patterns that the map cannot read api/a.go:21",
        ]
    );
}

#[test]
fn a_router_in_a_parameter_a_field_and_another_package() {
    let main = r#"package main

import (
	"net/http"

	"example.com/app/shop"
	"github.com/go-chi/chi/v5"
)

type server struct {
	router chi.Router
	shop   *shop.API
}

func main() {
	s := &server{router: chi.NewRouter(), shop: shop.New()}
	s.routes()
	outer := http.NewServeMux()
	outer.Handle("/site/", http.StripPrefix("/site", s.router))
	outer.Handle("/full/", s.router)
}

func (s *server) routes() {
	s.router.Mount("/shop", s.shop)
	s.router.Route("/a", admin)
	s.router.Route("/b", admin)
}

func admin(r chi.Router) { r.Get("/", index) }

func index(w http.ResponseWriter, r *http.Request) {}
"#;
    let shop = r#"package shop

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

type API struct{ inner *chi.Mux }

func New() *API {
	a := &API{inner: chi.NewRouter()}
	a.inner.Get("/books", a.list)
	return a
}

func (a *API) ServeHTTP(w http.ResponseWriter, r *http.Request) { a.inner.ServeHTTP(w, r) }

func (a *API) list(w http.ResponseWriter, r *http.Request) {}
"#;
    assert_eq!(
        routes(&[("main.go", main), ("shop/shop.go", shop)]),
        [
            "GET /a main.go:29",
            "GET /b main.go:29",
            "GET /shop/books shop/shop.go:13",
            "GET /site/a main.go:29",
            "GET /site/b main.go:29",
            "GET /site/shop/books shop/shop.go:13",
        ]
    );
}

#[test]
fn gin_echo_and_gorilla() {
    let text = r#"package main

import (
	"net/http"

	"github.com/gin-gonic/gin"
	"github.com/gorilla/mux"
	"github.com/labstack/echo/v4"
)

func routes() {
	g := gin.New()
	v1 := g.Group("/v1")
	{
		v1.GET("/a", auth, a)
		v1.Any("b", b)
		v1.Handle("PATCH", "/", c)
		v1.Match([]string{"GET", "POST"}, "/m", c)
	}
	e := echo.New()
	e.Add("PUT", "/d", d)
	e.Group("/x", auth).DELETE("/e", d, auth)
	r := mux.NewRouter()
	s := r.PathPrefix("/s").Subrouter()
	s.HandleFunc("/f", f).Methods("GET", http.MethodPost).Name("f")
	s.Path("/g").Methods("PUT").Handler(http.HandlerFunc(f))
	r.PathPrefix("/files/").Handler(files)
}
"#;
    assert_eq!(
        routes(&[("r.go", text)]),
        [
            "ANY /files/* r.go:27",
            "ANY /v1/b r.go:16",
            "DELETE /x/e r.go:22",
            "GET /s/f r.go:25",
            "GET /v1/a r.go:15",
            "GET /v1/m r.go:18",
            "PATCH /v1/ r.go:17",
            "POST /s/f r.go:25",
            "POST /v1/m r.go:18",
            "PUT /d r.go:21",
            "PUT /s/g r.go:26",
        ]
    );
}

#[test]
fn too_many_routes_stop_at_the_limit_with_an_entry() {
    let own: String = (0..=ikarita_model::Budget::ITEMS)
        .map(|at| format!("\thttp.HandleFunc(\"/r{at}\", nil)\n"))
        .collect();
    let text = format!("package a\n\nimport \"net/http\"\n\nfunc init() {{\n{own}}}\n");
    let found = routes(&[("a/a.go", &text)]);
    assert_eq!(found.len(), ikarita_model::Budget::ITEMS + 1);
    assert_eq!(
        found.last().map(String::as_str),
        Some("! entries of net-http-route over the limit of the map a/a.go:0")
    );
}

#[test]
fn a_text_that_doubles_itself_ends() {
    let mut text = "package a\n\nimport \"net/http\"\n\nconst a0 = \"/books\"\n".to_owned();
    for at in 1..60 {
        text.push_str(&format!("const a{at} = a{0} + a{0}\n", at - 1));
    }
    text.push_str("func init() { http.HandleFunc(a59, nil); http.HandleFunc(a1, nil) }\n");
    assert_eq!(
        routes(&[("a.go", &text)]),
        [
            "ANY /books/books a.go:65",
            "! net/http route patterns that the map cannot read a.go:65"
        ]
    );
}

#[test]
fn routers_that_hold_each_other_end() {
    let text = r#"package api

import "github.com/go-chi/chi/v5"

func one(r chi.Router) { r.Get("/one", h); two(r) }

func two(r chi.Router) { r.Get("/two", h); one(r) }
"#;
    assert_eq!(
        routes(&[("r.go", text)]),
        ["GET /one r.go:5", "GET /two r.go:7"]
    );
}
