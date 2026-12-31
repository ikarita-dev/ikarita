package server

import (
	"net/http"

	"example.com/garden/internal/admin"
	"example.com/garden/internal/api"
	"example.com/garden/internal/store/db"
	"github.com/go-chi/chi/v5"
)

// Handler gives the routes of the app.
func Handler(name, address string) http.Handler {
	plants := db.Open(name, address)
	r := chi.NewRouter()
	r.Get("/health", health)
	r.Get("/ready", ready(plants))
	r.Mount("/api", api.Routes(plants))
	r.Mount("/admin", admin.Routes(plants))
	return r
}
