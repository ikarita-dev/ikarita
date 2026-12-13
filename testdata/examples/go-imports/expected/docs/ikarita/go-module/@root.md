---
type: Part
title: "Go module example.com/market"
description: "Package market matches the orders of buyers and sellers."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/market`

# Go module `example.com/market`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package market matches the orders of buyers and sellers.

## Entry points and pages

None.

## Uses

- [Go module `tools/feed`](tools-feed.md) · exact · 1 relation of a part inside · [`market.go:7`](../../../market.go#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot{{"Go module example.com/market"}}:::this
  go_module__tools_feed{{"Go module tools/feed"}}
  go_module___Aroot --> go_module__tools_feed
  classDef this stroke-width:3px
```

## Inside

This level has 6 parts inside, 1 related part outside and 5 relations.

```mermaid
flowchart TB
  go_module__tools_feed{{"Go module tools/feed"}}:::outside
  subgraph go_module___Aroot ["Go module example.com/market"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__audit[["Go package audit · library"]]
    go_module___Aroot__ledger[["Go package ledger · library"]]
    go_module___Aroot__orders[["Go package orders · library"]]
    go_module___Aroot__queue[["Go package queue · library"]]
    go_module___Aroot__units[["Go package units · library"]]
  end
  go_module___Aroot___Aroot --> go_module__tools_feed
  go_module___Aroot___Aroot --> go_module___Aroot__orders
  go_module___Aroot__orders --> go_module___Aroot__ledger
  go_module___Aroot__orders --> go_module___Aroot__queue
  go_module___Aroot__orders --> go_module___Aroot__units
  classDef outside stroke-dasharray:4 3
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · library · Package market matches the orders of buyers and sellers. · uses 2, used by 0
- [Go package `audit`](@root/audit.md) · library · Package audit checks the orders. · uses 0, used by 0

### Row 2

- [Go package `ledger`](@root/ledger.md) · library · Package ledger writes each order in the ledger. · uses 0, used by 1
- [Go package `orders`](@root/orders.md) · library · Package orders keeps the open orders. · uses 3, used by 1
- [Go package `queue`](@root/queue.md) · library · Package queue holds the orders in a queue. · uses 0, used by 1
- [Go package `units`](@root/units.md) · library · Package units has the size of a lot. · uses 0, used by 1
