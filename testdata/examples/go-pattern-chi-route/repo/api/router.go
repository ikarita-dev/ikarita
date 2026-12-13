// Package api is the router of the web shop.
package api

import (
	"net/http"

	"github.com/go-chi/chi/v5"

	"example.com/chiroutes/admin"
)

// Service holds the handlers.
type Service struct{}

func (s *Service) list(w http.ResponseWriter, r *http.Request)   {}
func (s *Service) create(w http.ResponseWriter, r *http.Request) {}
func (s *Service) show(w http.ResponseWriter, r *http.Request)   {}
func (s *Service) cancel(w http.ResponseWriter, r *http.Request) {}

func auth(next http.Handler) http.Handler { return next }

var metrics http.Handler

func adminRouter() chi.Router { return admin.Router() }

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
