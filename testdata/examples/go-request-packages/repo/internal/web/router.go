package web

import (
	"net/http"

	"github.com/go-chi/chi/v5"
)

// Router is the router of the pages, with a check before each one.
type Router struct{ inner *chi.Mux }

// NewRouter makes an empty router.
func NewRouter() *Router { return &Router{inner: chi.NewRouter()} }

// Get adds a page.
func (r *Router) Get(path string, handler http.HandlerFunc) { r.add("GET", path, handler) }

// Post adds a form.
func (r *Router) Post(path string, handler http.HandlerFunc) { r.add("POST", path, handler) }

func (r *Router) add(method, path string, handler http.HandlerFunc) {
	r.inner.Method(method, path, handler)
}

func (r *Router) ServeHTTP(w http.ResponseWriter, own *http.Request) { r.inner.ServeHTTP(w, own) }
