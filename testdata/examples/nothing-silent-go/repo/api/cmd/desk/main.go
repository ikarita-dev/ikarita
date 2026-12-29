package main

import (
	"database/sql"
	"net/http"

	"github.com/go-chi/chi/v5"
)

type desk struct{ db *sql.DB }

func main() {
	d := &desk{}
	r := chi.NewRouter()
	r.Get("/beds", d.beds)
	r.Get("/visits", d.visits)
	r.Get("/version", d.version)
	_ = http.ListenAndServe(":3000", r)
}

func (d *desk) beds(w http.ResponseWriter, r *http.Request) {
	_, _ = d.db.Query("SELECT name FROM beds")
}

// Nothing in the repository makes the table visits.
func (d *desk) visits(w http.ResponseWriter, r *http.Request) {
	_, _ = d.db.Query("SELECT v.id FROM visits v JOIN beds b ON b.id = v.bed_id")
}

// The table of the tool that runs the migrations, and one of SQLite.
func (d *desk) version(w http.ResponseWriter, r *http.Request) {
	_, _ = d.db.Query("SELECT max(version_id) FROM goose_db_version")
	_, _ = d.db.Query("SELECT name FROM sqlite_master WHERE type = 'table'")
}
