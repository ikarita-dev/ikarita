package admin

import (
	"net/http"

	"example.com/garden/internal/store"
)

func (a *admin) plantsPage(w http.ResponseWriter, r *http.Request) { store.Plants(a.plants) }
