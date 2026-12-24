---
type: Part
title: "content folder internal/pages/locales"
description: "Content folder: files `2 .json`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `internal/pages/locales`

# content folder `internal/pages/locales`

- Kind: content folder
- Code: [`internal/pages/locales/`](../../../internal/pages/locales/)

## Used for

`bakery.dev/shop ›`

- [Go package `internal/pages`](../go-module/@root/internal-pages.md): Package pages holds the texts and the templates in the program. Reads `internal/pages/locales`.

## What it does

- Files: `2 .json`
- Shown at (approximate): `ANY /, ANY /static/, GET /about, GET /recipes/{name}`

## Uses

None.

## Used by

- [Go module `bakery.dev/shop`](../go-module/@root.md) · approximate · reads `internal/pages/locales`, 1 relation of a part inside · [`internal/pages/pages.go:10`](../../../internal/pages/pages.go#L10)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_internal_T2fpages_T2flocales[("content folder internal/pages/locales")]:::this
  go_module___Aroot{{"Go module bakery.dev/shop"}}
  go_module___Aroot -.-> data_store__content_folder_internal_T2fpages_T2flocales
  classDef this stroke-width:3px
```
