---
type: Part
title: "Go module example.com/shop"
description: "No description yet."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/shop`

# Go module `example.com/shop`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description yet.

## Entry points and pages

None.

## Uses

None.

## Used by

None.

## Neighbours

None.

## Inside

This part has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/shop"]
    go_module___Aroot__cmd_shop[["Go package cmd/shop · binary"]]
    go_module___Aroot__internal_stock[["Go package internal/stock · library"]]
  end
  go_module___Aroot__cmd_shop --> go_module___Aroot__internal_stock
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `cmd/shop`](@root/cmd-shop.md) · binary · Shop sells the stock. · uses 1, used by 0

### Row 2

- [Go package `internal/stock`](@root/internal-stock.md) · library · Package stock counts the items. · uses 0, used by 1
