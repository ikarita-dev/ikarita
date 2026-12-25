package main

import (
	"net/http"

	"github.com/go-chi/chi/v5"

	"example.com/workshop/internal/pages"
	"example.com/workshop/internal/views"
)

func (a *app) listTools(w http.ResponseWriter, r *http.Request) {
	tools, err := a.queries.ListTools(r.Context())
	if err != nil {
		http.Error(w, err.Error(), http.StatusInternalServerError)
		return
	}
	pages.Show(w, "tools", tools)
}

func (a *app) renameTool(w http.ResponseWriter, r *http.Request) {
	_ = a.queries.RenameTool(r.Context(), r.FormValue("name"), chi.URLParam(r, "id"))
}

// lend makes the handler of a new loan.
func (a *app) lend() http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if err := a.lender.Lend(r.Context(), r.FormValue("tool"), r.FormValue("member")); err != nil {
			http.Error(w, err.Error(), http.StatusConflict)
		}
	}
}

// requireMember runs before a handler.
func (a *app) requireMember(next http.HandlerFunc) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		if a.queries.Member(r.Context(), r.FormValue("member")).Err() != nil {
			http.Error(w, "no member", http.StatusForbidden)
			return
		}
		next(w, r)
	}
}

func memberRoutes(a *app) chi.Router {
	r := chi.NewRouter()
	r.Get("/{id}", func(w http.ResponseWriter, r *http.Request) {
		_ = views.Member("Ada").Render(r.Context(), w)
	})
	return r
}
