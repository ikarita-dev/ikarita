---
type: Part
title: "Go package cmd/shop"
description: "Command shop starts the server of the bakery."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › Go package `cmd/shop`

# Go package `cmd/shop`

- Kind: Go package
- Output: binary
- Code: [`cmd/shop/main.go`](../../../../cmd/shop/main.go)

## What it does

> Command shop starts the server of the bakery.

## Entry points and pages

- REST `ANY /` · [`cmd/shop/main.go:16`](../../../../cmd/shop/main.go#L16)
- REST `ANY /static/` · [`cmd/shop/main.go:15`](../../../../cmd/shop/main.go#L15)
- REST `GET /about` · [`cmd/shop/main.go:14`](../../../../cmd/shop/main.go#L14)
- REST `GET /recipes/{name}` · [`cmd/shop/main.go:13`](../../../../cmd/shop/main.go#L13)

## Uses

- [Go package `internal/pages`](internal-pages.md) · exact · Go import · [`cmd/shop/main.go:7`](../../../../cmd/shop/main.go#L7)
- [Go package `internal/recipes`](internal-recipes.md) · exact · Go import · [`cmd/shop/main.go:8`](../../../../cmd/shop/main.go#L8)
- [Go package `web`](web.md) · exact · Go import · [`cmd/shop/main.go:9`](../../../../cmd/shop/main.go#L9)
- [static folder `static`](static.md) · exact · serves `static` · [`cmd/shop/main.go:15`](../../../../cmd/shop/main.go#L15)

Indirect: 3 more parts, through the parts above.

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]:::this
  go_module___Aroot__internal_pages[["Go package internal/pages · library"]]
  go_module___Aroot__internal_recipes[["Go package internal/recipes · library"]]
  go_module___Aroot__web[["Go package web · library"]]
  go_module___Aroot__static["static folder static"]
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_pages
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_recipes
  go_module___Aroot__cmd_shop --> go_module___Aroot__web
  go_module___Aroot__cmd_shop --> go_module___Aroot__static
  classDef this stroke-width:3px
```
