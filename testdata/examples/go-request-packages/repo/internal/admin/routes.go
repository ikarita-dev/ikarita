package admin

import (
	"net/http"

	"example.com/garden/internal/store"
	"example.com/garden/internal/web"
)

type admin struct{ plants store.Driver }

// Routes gives the pages of the gardeners.
func Routes(plants store.Driver) http.Handler {
	own := &admin{plants: plants}
	m := web.NewRouter()
	m.Get("/plants", own.plantsPage)
	m.Post("/beds", own.newBed)
	return m
}
