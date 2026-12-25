// Command rootshop is a small shop with all its code beside go.mod.
package main

import (
	"html/template"
	"net/http"
	"path/filepath"
)

type settings struct {
	StaticParent string
	PagesParent  string
}

type shop struct {
	settings settings
	pages    map[string]*template.Template
}

func main() {
	app := &shop{pages: map[string]*template.Template{}}
	http.HandleFunc("/", app.home)
	files := http.FileServer(http.Dir(filepath.Join(app.settings.StaticParent, staticDir)))
	http.Handle("/static/", http.StripPrefix("/static/", files))
	http.ListenAndServe(":8080", nil)
}

func (app *shop) home(w http.ResponseWriter, r *http.Request) {
	app.pages["home.tmpl"].Execute(w, nil)
}
