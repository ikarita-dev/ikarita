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
- Go files outside a module
  - [`tools/seed/main.go`](../../tools/seed/main.go)
- Go imports that a replace directive sends to a different module
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services at an address that the code gives to a function of its own, which sends the request
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tables that only a job or a command uses
- tests, examples, benchmarks and build scripts
- the table visits, which no CREATE TABLE of the repository makes
  - [`api/cmd/desk/main.go:27`](../../api/cmd/desk/main.go#L27)

## Descriptions

2 of 2 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

- [Go module `api`](go-module/api.md) · [`api/go.mod`](../../api/go.mod)
- [Go package `api/cmd/desk`](go-module/api/cmd-desk.md) · [`api/cmd/desk/main.go`](../../api/cmd/desk/main.go)

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  go_module__api{{"Go module api"}}
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `api`](go-module/api.md) · No description yet. · uses 0, used by 0
