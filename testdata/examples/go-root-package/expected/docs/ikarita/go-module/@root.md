---
type: Part
title: "Go module example.com/rootshop"
description: "Command rootshop is a small shop with all its code beside go.mod."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/rootshop`

# Go module `example.com/rootshop`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Command rootshop is a small shop with all its code beside go.mod.

## Entry points and pages

- REST `ANY /` · [Go package `.`](@root/@root.md) · [`main.go:22`](../../../main.go#L22)
- REST `ANY /static/` · [Go package `.`](@root/@root.md) · [`main.go:24`](../../../main.go#L24)

## Uses

None.

## Used by

None.

## Addresses to check

- `pages/home.tmpl`: `/`

## Neighbours

None.

## Inside

This part has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/rootshop"]
    go_module___Aroot___Aroot[["Go package . · binary"]]
    go_module___Aroot__assets_docs[["Go package assets/docs · library"]]
    go_module___Aroot__static["static folder static"]
  end
  go_module___Aroot___Aroot --> go_module___Aroot__static
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · binary · Command rootshop is a small shop with all its code beside go.mod. · uses 1, used by 0
- [Go package `assets/docs`](@root/assets-docs.md) · library · Package docs describes the addresses. · uses 0, used by 0

### Row 2

- [static folder `static`](@root/static.md) · Static folder: files `1 .css`. · uses 0, used by 1
