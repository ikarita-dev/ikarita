---
type: Part
title: "static folder static"
description: "Static folder: files `1 .svg, 1 .txt`."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `bakery.dev/shop`](../@root.md) › static folder `static`

# static folder `static`

- Kind: static folder
- Code: [`static/`](../../../../static/)

## What it does

- Files: `1 .svg, 1 .txt`
- Served at: `/static`

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/shop`](cmd-shop.md) · exact · serves `static` · [`cmd/shop/main.go:15`](../../../../cmd/shop/main.go#L15)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
  go_module___Aroot__static["static folder static"]:::this
  go_module___Aroot__cmd_shop --> go_module___Aroot__static
  classDef this stroke-width:3px
```
