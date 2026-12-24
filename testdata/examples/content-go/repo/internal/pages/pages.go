// Package pages holds the texts and the templates in the program.
package pages

import (
	"embed"
	"html/template"
	"net/http"
)

//go:embed locales/*.json
var locales embed.FS

//go:embed templates
var templates embed.FS

//go:embed migrations/*.sql
var migrations embed.FS

var about = template.Must(template.ParseFS(templates, "templates/*.html"))

// About shows the page about the bakery.
func About(w http.ResponseWriter, r *http.Request) {
	about.Execute(w, nil)
}
