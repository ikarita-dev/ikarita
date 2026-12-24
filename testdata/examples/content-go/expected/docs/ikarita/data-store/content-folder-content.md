---
type: Part
title: "content folder content"
description: "Content folder: files `2 .md`."
x-ikarita-format: "1"
---

[Map](../README.md) › content folder `content`

# content folder `content`

- Kind: content folder
- Code: [`content/`](../../../content/)

## Used for

`bakery.dev/shop ›`

- [Go package `internal/recipes`](../go-module/@root/internal-recipes.md): Package recipes shows the recipes of the bakery. Reads `content`.

## What it does

- Files: `2 .md`
- Folders: `recipes`
- Shown at (approximate): `ANY /, ANY /static/, GET /about, GET /recipes/{name}`

## Uses

None.

## Used by

- [Go module `bakery.dev/shop`](../go-module/@root.md) · approximate · reads `content`, 1 relation of a part inside · [`internal/recipes/recipes.go:14`](../../../internal/recipes/recipes.go#L14)

## Neighbours

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]:::this
  go_module___Aroot{{"Go module bakery.dev/shop"}}
  go_module___Aroot -.-> data_store__content_folder_content
  classDef this stroke-width:3px
```
