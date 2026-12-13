---
type: Part
title: "Go package orders"
description: "Package orders keeps the open orders."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/market`](../@root.md) › Go package `orders`

# Go package `orders`

- Kind: Go package
- Output: library
- Code: [`orders/orders.go`](../../../../orders/orders.go)

## What it does

> Package orders keeps the open orders.

## Entry points and pages

None.

## Uses

- [Go package `ledger`](ledger.md) · exact · Go import · [`orders/orders.go:8`](../../../../orders/orders.go#L8)
- [Go package `queue`](queue.md) · exact · Go import · [`orders/orders.go:10`](../../../../orders/orders.go#L10)
- [Go package `units`](units.md) · exact · Go import · [`orders/orders.go:9`](../../../../orders/orders.go#L9)

## Used by

- [Go package `.`](@root.md) · exact · Go import · [`market.go:8`](../../../../market.go#L8)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · library"]]
  go_module___Aroot__ledger[["Go package ledger · library"]]
  go_module___Aroot__orders[["Go package orders · library"]]:::this
  go_module___Aroot__queue[["Go package queue · library"]]
  go_module___Aroot__units[["Go package units · library"]]
  go_module___Aroot___Aroot --> go_module___Aroot__orders
  go_module___Aroot__orders --> go_module___Aroot__ledger
  go_module___Aroot__orders --> go_module___Aroot__queue
  go_module___Aroot__orders --> go_module___Aroot__units
  classDef this stroke-width:3px
```
