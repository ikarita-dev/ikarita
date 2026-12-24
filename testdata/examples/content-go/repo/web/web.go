// Package web holds the files of the website.
package web

import (
	"embed"
	"io/fs"
)

//go:embed all:site
var files embed.FS

// Files gives the files of the website.
func Files() fs.FS {
	sub, err := fs.Sub(files, "site")
	if err != nil {
		panic(err)
	}
	return sub
}
