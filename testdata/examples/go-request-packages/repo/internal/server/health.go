package server

import (
	"net/http"

	"example.com/garden/internal/clock"
	"example.com/garden/internal/store"
)

func health(w http.ResponseWriter, r *http.Request) { w.Write([]byte(clock.Now())) }

// ready asks the database and each table one time.
func ready(plants store.Driver) http.HandlerFunc {
	return func(w http.ResponseWriter, r *http.Request) {
		plants.DB().Ping()
		store.Plants(plants)
		store.Bed(plants, "1")
		store.Harvest(plants)
		store.Sow(plants)
		store.Water(plants)
	}
}
