package api

import (
	"net/http"

	"example.com/garden/internal/store"
	"github.com/go-chi/chi/v5"
)

type api struct{ plants store.Driver }

// Routes gives the routes of the public pages.
func Routes(plants store.Driver) http.Handler {
	own := &api{plants: plants}
	r := chi.NewRouter()
	r.Get("/plants", own.listPlants)
	r.Post("/plants", own.addPlant)
	r.Get("/beds/{id}", own.showBed)
	return r
}
