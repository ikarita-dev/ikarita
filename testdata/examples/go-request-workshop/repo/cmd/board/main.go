// The board shows the news of the workshop on two old servers.
package main

import (
	"net/http"

	"github.com/gorilla/mux"
	"github.com/labstack/echo/v4"

	"example.com/workshop/internal/clock"
)

func main() {
	old := mux.NewRouter()
	api := old.PathPrefix("/api").Subrouter()
	api.HandleFunc("/news", news).Methods(http.MethodGet, http.MethodHead)
	api.Methods("PUT").Path("/news/{id}").HandlerFunc(change)
	go func() { _ = http.ListenAndServe(":8082", old) }()

	e := echo.New()
	board := e.Group("/board")
	board.GET("/today", today, onlyInside)
	_ = e.Start(":8083")
}

func news(http.ResponseWriter, *http.Request) {}

func change(http.ResponseWriter, *http.Request) {}

func today(c echo.Context) error {
	return c.String(http.StatusOK, clock.Today())
}

func onlyInside(next echo.HandlerFunc) echo.HandlerFunc {
	return next
}
