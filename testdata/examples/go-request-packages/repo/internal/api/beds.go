package api

import (
	"net/http"

	"example.com/garden/internal/store"
)

func (a *api) showBed(w http.ResponseWriter, r *http.Request) { store.Bed(a.plants, r.PathValue("id")) }
