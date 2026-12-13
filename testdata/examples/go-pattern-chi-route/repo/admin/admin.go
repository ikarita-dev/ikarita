// Package admin is the router of the staff.
package admin

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

// The path of the report, which is not a string literal in a route.
var reportPath = "/report"

func handler(w http.ResponseWriter, r *http.Request) {}

// Router gives the routes of the staff. The caller mounts it under a
// prefix that the map does not join.
func Router() chi.Router {
	r := chi.NewMux()
	r.Put("/stock", handler)
	r.Patch("/stock/{id}", handler)
	r.Head("/stock", handler)
	r.Options("/stock", handler)
	r.Connect("/tunnel", handler)
	r.Trace("/trace", handler)
	r.Delete("/stock/{id}", handler)
	r.MethodFunc("purge", "/cache", handler)
	r.HandleFunc("GET /health", handler)
	r.Route("/v1/", func(v1 chi.Router) {
		v1.Route("/users", func(users chi.Router) {
			users.Get("/", handler)
			users.Get("/{id}/*", handler)
		})
	})
	r.Get(reportPath, handler)
	r.Get("report", handler)
	r.Route(reportPath, func(inner chi.Router) { inner.Get("/day", handler) })
	// A router written in the call of Mount: its routes get the prefix.
	r.Mount("/reports", func() chi.Router {
		reports := chi.NewRouter()
		reports.Get("/week", handler)
		reports.Route("/month", func(month chi.Router) { month.Get("/", handler) })
		return reports
	}())
	return r
}
