---
type: Part
title: "Go package internal/pages"
description: "Package pages holds the texts and the templates in the program."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › Go package `internal/pages`

# Go package `internal/pages`

- Kind: Go package
- Output: library
- Code: [`internal/pages/pages.go`](../../../../internal/pages/pages.go)

## What it does

> Package pages holds the texts and the templates in the program.

## Entry points and pages

None.

## Uses

- [content folder `internal/pages/locales`](../../data-store/content-folder-internal~2fpages~2flocales.md) · approximate · reads `internal/pages/locales` · [`internal/pages/pages.go:10`](../../../../internal/pages/pages.go#L10)

## Used by

- [Go package `cmd/shop`](cmd-shop.md) · exact · Go import · [`cmd/shop/main.go:7`](../../../../cmd/shop/main.go#L7)

## Addresses to check

- `pages.go`: `/about`

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_internal_T2fpages_T2flocales[("content folder internal/pages/locales")]:::outside
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
  go_module___Aroot__internal_pages[["Go package internal/pages · library"]]:::this
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_pages
  go_module___Aroot__internal_pages -.-> data_store__content_folder_internal_T2fpages_T2flocales
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
