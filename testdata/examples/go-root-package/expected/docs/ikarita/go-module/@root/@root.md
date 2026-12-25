---
type: Part
title: "Go package ."
description: "Command rootshop is a small shop with all its code beside go.mod."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/rootshop`](../@root.md) › Go package `.`

# Go package `.`

- Kind: Go package
- Output: binary
- Code: [`main.go`](../../../../main.go)

## What it does

> Command rootshop is a small shop with all its code beside go.mod.

## Entry points and pages

- REST `ANY /` · [`main.go:22`](../../../../main.go#L22)
- REST `ANY /static/` · [`main.go:24`](../../../../main.go#L24)

## Uses

- [static folder `static`](static.md) · exact · serves `static` · [`main.go:23`](../../../../main.go#L23)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · binary"]]:::this
  go_module___Aroot__static["static folder static"]
  go_module___Aroot___Aroot --> go_module___Aroot__static
  classDef this stroke-width:3px
```
