// The desk is the website of the workshop.
package main

import (
	"database/sql"
	"log"
	"net/http"

	"github.com/go-chi/chi/v5"

	"example.com/workshop/internal/pages"
	"example.com/workshop/internal/paths"
	"example.com/workshop/internal/stock"
	"example.com/workshop/internal/store"
)

type app struct {
	queries *store.Queries
	lender  stock.Lender
}

func main() {
	db, err := sql.Open("sqlite", "workshop.db")
	if err != nil {
		log.Fatal(err)
	}
	a := &app{queries: store.New(db), lender: &stock.Shelf{DB: db}}
	log.Fatal(http.ListenAndServe(":8080", a.routes()))
}

func (a *app) routes() http.Handler {
	r := chi.NewRouter()
	r.Use(a.count)
	r.Get("/", func(w http.ResponseWriter, r *http.Request) {
		pages.Show(w, "missing", nil)
	})
	r.Get(paths.Tools, a.listTools)
	r.Post(paths.Tool, a.requireMember(a.renameTool))
	r.Route("/loans", func(r chi.Router) {
		r.Post("/", a.lend())
		r.Mount("/members", memberRoutes(a))
	})
	r.Mount(paths.Admin, adminRoutes(a))
	r.Handle("/static/*", http.StripPrefix("/static/", http.FileServer(http.Dir("web/static"))))
	return r
}

// count is a function that the router runs for each request.
func (a *app) count(next http.Handler) http.Handler {
	return http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
		a.queries.Visit(r.Context(), r.URL.Path)
		next.ServeHTTP(w, r)
	})
}
