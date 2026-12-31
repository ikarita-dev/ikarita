package main

import (
	"net/http"

	"example.com/garden/internal/server"
)

func main() {
	http.ListenAndServe(":80", server.Handler("sqlite", "garden.db"))
}
