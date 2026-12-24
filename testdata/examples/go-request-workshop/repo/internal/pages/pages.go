// Package pages shows the templates of the workshop.
package pages

import (
	"html/template"
	"net/http"
)

var all = template.Must(template.ParseGlob("web/templates/*.html"))

// Show shows one page.
func Show(w http.ResponseWriter, name string, data any) {
	if err := all.ExecuteTemplate(w, name+".html", data); err != nil {
		http.Error(w, "select another page from the menu", http.StatusInternalServerError)
	}
}
