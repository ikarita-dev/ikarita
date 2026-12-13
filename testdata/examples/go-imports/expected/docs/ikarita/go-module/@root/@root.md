---
type: Part
title: "Go package ."
description: "Package market matches the orders of buyers and sellers."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/market`](../@root.md) › Go package `.`

# Go package `.`

- Kind: Go package
- Output: library
- Code: [`market.go`](../../../../market.go)

## What it does

> Package market matches the orders of buyers and sellers.

## Entry points and pages

None.

## Uses

- [Go module `tools/feed`](../tools-feed.md) · exact · 1 relation of a part inside · [`market.go:7`](../../../../market.go#L7)
- [Go package `orders`](orders.md) · exact · Go import · [`market.go:8`](../../../../market.go#L8)

Indirect: 3 more parts, through the parts above.

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module__tools_feed{{"Go module tools/feed"}}:::outside
  go_module___Aroot___Aroot[["Go package . · library"]]:::this
  go_module___Aroot__orders[["Go package orders · library"]]
  go_module___Aroot___Aroot --> go_module__tools_feed
  go_module___Aroot___Aroot --> go_module___Aroot__orders
  classDef this stroke-width:3px
  classDef outside stroke-dasharray:4 3
```
