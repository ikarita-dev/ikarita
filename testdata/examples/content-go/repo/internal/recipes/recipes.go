// Package recipes shows the recipes of the bakery.
package recipes

import (
	"net/http"
	"os"
	"path/filepath"
)

const folder = "content/recipes"

// Show writes one recipe.
func Show(w http.ResponseWriter, r *http.Request) {
	text, err := os.ReadFile(filepath.Join(folder, r.PathValue("name")+".md"))
	if err != nil {
		http.NotFound(w, r)
		return
	}
	w.Write(text)
}

// Load reads a file that a person names: its folder is not in the code.
func Load(path string) ([]byte, error) {
	return os.ReadFile(path)
}
