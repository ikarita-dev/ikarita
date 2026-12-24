---
type: Part
title: "Go package internal/stock"
description: "Package stock counts the items."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/shop`](../@root.md) › Go package `internal/stock`

# Go package `internal/stock`

- Kind: Go package
- Output: library
- Code: [`internal/stock/stock.go`](../../../../internal/stock/stock.go)

## What it does

> Package stock counts the items.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/shop`](cmd-shop.md) · exact · Go import · [`cmd/shop/main.go:4`](../../../../cmd/shop/main.go#L4)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
  go_module___Aroot__internal_stock[["Go package internal/stock · library"]]:::this
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_stock
  classDef this stroke-width:3px
```
