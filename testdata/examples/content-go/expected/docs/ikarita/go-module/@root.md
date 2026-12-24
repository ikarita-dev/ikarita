---
type: Part
title: "Go module bakery.dev/shop"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `bakery.dev/shop`

# Go module `bakery.dev/shop`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description yet.

## Entry points and pages

- REST `ANY /` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/main.go:16`](../../../cmd/shop/main.go#L16)
- REST `ANY /static/` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/main.go:15`](../../../cmd/shop/main.go#L15)
- REST `GET /about` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/main.go:14`](../../../cmd/shop/main.go#L14)
- REST `GET /recipes/{name}` · [Go package `cmd/shop`](@root/cmd-shop.md) · [`cmd/shop/main.go:13`](../../../cmd/shop/main.go#L13)

## Uses

- [content folder `content`](../data-store/content-folder-content.md) · approximate · reads `content`, 1 relation of a part inside · [`internal/recipes/recipes.go:14`](../../../internal/recipes/recipes.go#L14)
- [content folder `internal/pages/locales`](../data-store/content-folder-internal~2fpages~2flocales.md) · approximate · reads `internal/pages/locales`, 1 relation of a part inside · [`internal/pages/pages.go:10`](../../../internal/pages/pages.go#L10)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_internal_T2fpages_T2flocales[("content folder internal/pages/locales")]
  go_module___Aroot{{"Go module bakery.dev/shop"}}:::this
  go_module___Aroot -.-> data_store__content_folder_content
  go_module___Aroot -.-> data_store__content_folder_internal_T2fpages_T2flocales
  classDef this stroke-width:3px
```

## Inside

This part has 6 parts inside, 2 related parts outside and 7 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  data_store__content_folder_internal_T2fpages_T2flocales[("content folder internal/pages/locales")]:::outside
  subgraph go_module___Aroot ["Go module bakery.dev/shop"]
    go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
    go_module___Aroot__internal_pages[["Go package internal/pages · library"]]
    go_module___Aroot__internal_recipes[["Go package internal/recipes · library"]]
    go_module___Aroot__web[["Go package web · library"]]
    go_module___Aroot__static["static folder static"]
    go_module___Aroot__site["static folder site"]
  end
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_pages
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_recipes
  go_module___Aroot__cmd_shop --> go_module___Aroot__web
  go_module___Aroot__cmd_shop --> go_module___Aroot__static
  go_module___Aroot__internal_pages -.-> data_store__content_folder_internal_T2fpages_T2flocales
  go_module___Aroot__internal_recipes -.-> data_store__content_folder_content
  go_module___Aroot__web --> go_module___Aroot__site
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `cmd/shop`](@root/cmd-shop.md) · binary · Command shop starts the server of the bakery. · uses 4, used by 0

### Row 2

- [Go package `internal/pages`](@root/internal-pages.md) · library · Package pages holds the texts and the templates in the program. · uses 1, used by 1
- [Go package `internal/recipes`](@root/internal-recipes.md) · library · Package recipes shows the recipes of the bakery. · uses 1, used by 1
- [Go package `web`](@root/web.md) · library · Package web holds the files of the website. · uses 1, used by 1
- [static folder `static`](@root/static.md) · Static folder: files `1 .svg, 1 .txt`. · uses 0, used by 1
- [static folder `web/site`](@root/site.md) · Static folder: files `1 .css, 1 .html`. · uses 0, used by 1
