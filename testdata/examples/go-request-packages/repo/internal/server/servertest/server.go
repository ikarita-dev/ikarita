// Package servertest runs a server for the tests.
package servertest

import (
	"net/http"
	"net/http/httptest"
	"testing"

	"example.com/garden/internal/mail"
)

// Start runs a small server for a test.
func Start(t *testing.T) *httptest.Server {
	mux := http.NewServeMux()
	mux.HandleFunc("GET /feed", feed)
	mux.HandleFunc("GET /broken", feed)
	server := httptest.NewServer(mux)
	t.Cleanup(server.Close)
	return server
}

func feed(w http.ResponseWriter, r *http.Request) { mail.Letter(w) }
