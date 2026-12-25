---
type: Part
title: "static folder static"
description: "Static folder: files `1 .css`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/rootshop`](../@root.md) › static folder `static`

# static folder `static`

- Kind: static folder
- Code: [`static/`](../../../../static/)

## What it does

- Files: `1 .css`
- Served at: `/static`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `.`](@root.md) · exact · serves `static` · [`main.go:23`](../../../../main.go#L23)

## Addresses to check

- `app.css`: `/`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · binary"]]
  go_module___Aroot__static["static folder static"]:::this
  go_module___Aroot___Aroot --> go_module___Aroot__static
  classDef this stroke-width:3px
```
