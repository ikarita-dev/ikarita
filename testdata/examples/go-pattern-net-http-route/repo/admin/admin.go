// Package admin answers the requests of the staff.
package admin

import (
	"net/http"
	"strings"
)

// The prefix of each path of the staff.
const prefix = "/staff"

func newMux() *http.ServeMux {
	return http.NewServeMux()
}

// Register adds the routes of the staff to each mux.
func Register(muxes map[string]*http.ServeMux) {
	built := http.NewServeMux()
	built.HandleFunc("get /orders", orders)
	literal := &http.ServeMux{}
	literal.HandleFunc("POST /orders/{id}/refund", refund)
	made := newMux()
	made.Handle("DELETE\t/orders/{id}", http.HandlerFunc(orders))
	http.DefaultServeMux.HandleFunc("/ping", ping)
	http.Handle(prefix+"/report", http.HandlerFunc(orders))
	http.HandleFunc("report", ping)
	muxes["main"].HandleFunc("/unknown", ping)
	_ = strings.ToUpper(prefix)
}

func orders(w http.ResponseWriter, r *http.Request) {}

func refund(w http.ResponseWriter, r *http.Request) {}

func ping(w http.ResponseWriter, r *http.Request) {}
