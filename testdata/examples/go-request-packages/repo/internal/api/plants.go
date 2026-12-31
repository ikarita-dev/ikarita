package api

import (
	"net/http"

	"example.com/garden/internal/clock"
	"example.com/garden/internal/store"
)

func (a *api) listPlants(w http.ResponseWriter, r *http.Request) {
	store.Plants(a.plants)
}

func (a *api) addPlant(w http.ResponseWriter, r *http.Request) {
	store.AddPlant(a.plants, clock.Now())
}
