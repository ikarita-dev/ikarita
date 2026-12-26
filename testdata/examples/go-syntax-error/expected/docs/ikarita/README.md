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
- files with a syntax error
  - [`afterimports/after.go`](../../afterimports/after.go)
  - [`inclause/clause.go`](../../inclause/clause.go)
  - [`inimports/in.go`](../../inimports/in.go)
  - [`notutf8/bytes.go`](../../notutf8/bytes.go)
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Rails, Next.js, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Descriptions

3 of 7 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go package `inclause`](go-module/@root/inclause.md) · [`inclause/clause.go`](../../inclause/clause.go)
- [Go package `inimports`](go-module/@root/inimports.md) · [`inimports/in.go`](../../inimports/in.go)
- [Go package `notutf8`](go-module/@root/notutf8.md) · [`notutf8/bytes.go`](../../notutf8/bytes.go)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/scanner"}}
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/scanner`](go-module/@root.md) · Package scanner reads the tokens of a text. · uses 0, used by 0
