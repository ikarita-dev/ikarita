---
type: Part
title: "Go package ledger"
description: "Package ledger writes each order in the ledger."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/market`](../@root.md) › Go package `ledger`

# Go package `ledger`

- Kind: Go package
- Output: library
- Code: [`ledger/ledger.go`](../../../../ledger/ledger.go)

## What it does

> Package ledger writes each order in the ledger.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Go package `orders`](orders.md) · exact · Go import · [`orders/orders.go:8`](../../../../orders/orders.go#L8)

Indirect: 1 more part, through the parts above.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__ledger[["Go package ledger · library"]]:::this
  go_module___Aroot__orders[["Go package orders · library"]]
  go_module___Aroot__orders --> go_module___Aroot__ledger
  classDef this stroke-width:3px
```
