// The status server says if the workshop is open.
package main

import (
	"net/http"

	"example.com/workshop/internal/clock"
	"example.com/workshop/internal/notify"
)

type route struct {
	pattern string
	answer  http.HandlerFunc
}

type server struct {
	mux    *http.ServeMux
	sender notify.Sender
}

func main() {
	s := &server{mux: http.NewServeMux(), sender: notify.Mail{}}
	for _, own := range []route{
		{"GET /open", s.open},
		{"POST /bell", s.bell},
	} {
		s.mux.HandleFunc(own.pattern, own.answer)
	}
	outer := http.NewServeMux()
	outer.Handle("/status/", http.StripPrefix("/status", s.mux))
	_ = http.ListenAndServe(":8081", outer)
}

func (s *server) open(w http.ResponseWriter, _ *http.Request) {
	_, _ = w.Write([]byte(clock.Today()))
}

func (s *server) bell(http.ResponseWriter, *http.Request) {
	_ = s.sender.Send("desk", "Ring")
}
