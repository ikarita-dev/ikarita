---
type: Map
title: "Map of this repository"
description: "The map of the architecture of this repository, made from its code by ikarita."
x-ikarita-format: "1"
x-ikarita-version: "0.0.0"
---

# Map of this repository

ikarita writes the files in this folder from the code, at each commit. Do not edit them by hand. To write them again, run `ikarita map`. Each part has a page. This page shows the parts at the top of the repository.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- chi route patterns that the map cannot read
  - [`admin/admin.go:34`](../../admin/admin.go#L34)
  - [`admin/admin.go:35`](../../admin/admin.go#L35)
  - [`admin/admin.go:36`](../../admin/admin.go#L36)
- chi routes in a router that Mount or Route gets from a variable or a function
- entry points of frameworks with no pattern
- net/http routes on a mux that the map does not know by its type or its constructor
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel and Axum

## Descriptions

1 of 3 parts has no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `example.com/chiroutes`](go-module/@root.md) · [`go.mod`](../../go.mod)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/chiroutes"}}
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/chiroutes`](go-module/@root.md) · No description yet. · uses 0, used by 0
