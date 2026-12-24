package main

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

type adminPage struct {
	app *app
}

// ServeHTTP answers the first page of the administration.
func (p adminPage) ServeHTTP(w http.ResponseWriter, r *http.Request) {
	_, _ = p.app.queries.ListTools(r.Context())
}

func adminRoutes(a *app) http.Handler {
	r := chi.NewRouter()
	r.Method(http.MethodGet, "/", adminPage{app: a})
	r.Get("/export/{table}", a.export)
	return r
}

func (a *app) export(w http.ResponseWriter, r *http.Request) {
	rows, err := a.queries.Export(r.Context(), chi.URLParam(r, "table"))
	if err != nil {
		return
	}
	_ = rows.Close()
}
