// Package router routes the requests with chi.
package router

import "github.com/go-chi/chi/v5"

// New makes the router.
func New() *chi.Mux {
	return chi.NewRouter()
}
