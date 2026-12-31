package admin

import (
	"net/http"

	"example.com/garden/internal/store"
)

func (a *admin) newBed(w http.ResponseWriter, r *http.Request) { store.Bed(a.plants, "new") }
