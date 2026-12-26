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

2 of 8 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `tools/export`](go-module/tools-export.md) · [`tools/export/go.mod`](../../tools/export/go.mod)
- [Go package `empty`](go-module/@root/empty.md) · [`empty/empty.go`](../../empty/empty.go)

## The top of the repository

The top of the repository has 2 parts and 0 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/catalog"}}
  go_module__tools_export{{"Go module tools/export"}}
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/catalog`](go-module/@root.md) · Package catalog keeps the list of products of the shop. · uses 0, used by 0
- [Go module `tools/export`](go-module/tools-export.md) · No description yet. · uses 0, used by 0
