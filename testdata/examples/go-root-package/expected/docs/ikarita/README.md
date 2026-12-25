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

A page with the section "Addresses to check" names the addresses that can use its file: check them after a change of it. An address that uses it only through an interface of a library, a function that a library or a template calls, a function that the code keeps in a field or a list, or a job or a goroutine that does not start in the request is not in this list.

## What the map did not look for

- Go code that build constraints exclude for linux/amd64
- Go imports that a replace directive sends to a different module
- SQL tables
- UTCP entry points
- a static folder that a configuration of the framework moves
- calls over the network with no fixed address or path in the code
- calls through a trait
- entry points of frameworks with no pattern
- outside services and databases that no package of the catalog names
- pages that show a content folder through more than 6 steps, or with no line of the map
- services that the code reaches by an address from configuration or a variable
- static folders of Go code in a library other than net/http, Gin, Echo and Fiber
- tests, examples, benchmarks and build scripts
- the difference between a read and a write
- the path of a request in an app of a framework other than CakePHP, Laravel, Axum, net/http, chi, Gin, Echo and gorilla/mux

## Languages that the map cannot read

- Shell: 1 file

## Descriptions

0 of 3 parts have no description.

The description of a part is its entry in `docs/ikarita/descriptions/`, else its doc comment in the code.

## The top of the repository

The top of the repository has 1 part and 0 relations.

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/rootshop"}}
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle. The data stores are in the last rows.

### Row 1

- [Go module `example.com/rootshop`](go-module/@root.md) · Command rootshop is a small shop with all its code beside go.mod. · uses 0, used by 0
