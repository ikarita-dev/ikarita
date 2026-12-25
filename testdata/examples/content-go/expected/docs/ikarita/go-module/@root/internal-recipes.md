---
type: Part
title: "Go package internal/recipes"
description: "Package recipes shows the recipes of the bakery."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › Go package `internal/recipes`

# Go package `internal/recipes`

- Kind: Go package
- Output: library
- Code: [`internal/recipes/recipes.go`](../../../../internal/recipes/recipes.go)

## What it does

> Package recipes shows the recipes of the bakery.

## Entry points and pages

None.

## Uses

- [content folder `content`](../../data-store/content-folder-content.md) · approximate · reads `content` · [`internal/recipes/recipes.go:14`](../../../../internal/recipes/recipes.go#L14)

## Used by

- [Go package `cmd/shop`](cmd-shop.md) · exact · Go import · [`cmd/shop/main.go:8`](../../../../cmd/shop/main.go#L8)

## Addresses to check

- `recipes.go`: `/recipes/{name}`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::outside
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
  go_module___Aroot__internal_recipes[["Go package internal/recipes · library"]]:::this
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_recipes
  go_module___Aroot__internal_recipes -.-> data_store__content_folder_content
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
