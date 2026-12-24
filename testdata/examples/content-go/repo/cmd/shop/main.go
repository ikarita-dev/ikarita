// Command shop starts the server of the bakery.
package main

import (
	"net/http"

	"bakery.dev/shop/internal/pages"
	"bakery.dev/shop/internal/recipes"
	"bakery.dev/shop/web"
)

func main() {
	http.HandleFunc("GET /recipes/{name}", recipes.Show)
	http.HandleFunc("GET /about", pages.About)
	http.Handle("/static/", http.StripPrefix("/static/", http.FileServer(http.Dir("static"))))
	http.Handle("/", http.FileServer(http.FS(web.Files())))
	http.ListenAndServe(":8080", nil)
}
