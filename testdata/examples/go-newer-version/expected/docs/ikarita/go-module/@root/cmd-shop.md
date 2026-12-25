---
type: Part
title: "Go package cmd/shop"
description: "Shop sells the stock."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/shop`](../@root.md) › Go package `cmd/shop`

# Go package `cmd/shop`

- Kind: Go package
- Output: binary
- Code: [`cmd/shop/main.go`](../../../../cmd/shop/main.go)

## What it does

> Shop sells the stock.

## Entry points and pages

None.

## Uses

- [Go package `internal/stock`](internal-stock.md) · exact · Go import · [`cmd/shop/main.go:4`](../../../../cmd/shop/main.go#L4)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]:::this
  go_module___Aroot__internal_stock[["Go package internal/stock · library"]]
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_stock
  classDef this stroke-width:3px
```
