// Package api answers the requests of the web shop.
package api

import "net/http"

func Routes(mux *http.ServeMux) {
	mux.HandleFunc("GET /products/{id}", showProduct)
	mux.Handle("/static/", files)
}

func init() { http.HandleFunc("example.com/health", health) }

var files = http.FileServer(http.Dir("static"))

func showProduct(w http.ResponseWriter, r *http.Request) {}

func health(w http.ResponseWriter, r *http.Request) {}
