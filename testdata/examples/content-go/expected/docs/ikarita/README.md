---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## Addresses to check

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. This list can miss an address. The map does not follow a call through an interface of a library, a field or a list. It also does not follow a function that a library or a template calls, or a job or a goroutine that starts outside the request.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- content folders that the code names by a path that is not a fixed text
  - [`internal/recipes/recipes.go:24`](../../internal/recipes/recipes.go#L24)
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

1 of 5 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `bakery.dev/shop`](go-module/@root.md) · [`go.mod`](../../go.mod)

## The top of the repository

The top of the repository has 3 parts and 2 relations.

```mermaid
flowchart TB
  data_store__content_folder_content[("content folder content")]
  data_store__content_folder_internal_T2fpages_T2flocales[("content folder internal/pages/locales")]
  go_module___Aroot{{"Go module bakery.dev/shop"}}
  go_module___Aroot -.-> data_store__content_folder_content
  go_module___Aroot -.-> data_store__content_folder_internal_T2fpages_T2flocales
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `bakery.dev/shop`](go-module/@root.md) · No description yet. · uses 2, used by 0

### Row 2

- [content folder `content`](data-store/content-folder-content.md) · Content folder: files `2 .md`. · uses 0, used by 1
- [content folder `internal/pages/locales`](data-store/content-folder-internal~2fpages~2flocales.md) · Content folder: files `2 .json`. · uses 0, used by 1
