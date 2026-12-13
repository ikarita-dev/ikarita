---
type: Part
title: "Go module example.com/catalog"
description: "Package catalog keeps the list of products of the shop."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/catalog`

# Go module `example.com/catalog`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package catalog keeps the list of products of the shop.
>
> Each product has a kind and a price.
>
> The catalog also reads the list of suppliers.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 5 parts inside, 0 related parts outside and 0 relations.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/catalog"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__empty[["Go package empty · library"]]
    go_module___Aroot__labels[["Go package labels · library"]]
    go_module___Aroot__prices[["Go package prices · library"]]
    go_module___Aroot__stock[["Go package stock · library"]]
  end
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · library · Package catalog keeps the list of products of the shop. · uses 0, used by 0
- [Go package `empty`](@root/empty.md) · library · No description in the code. · uses 0, used by 0
- [Go package `labels`](@root/labels.md) · library · Package labels prints the labels of the shelves. · uses 0, used by 0
- [Go package `prices`](@root/prices.md) · library · Package prices computes the price of each product with its tax. · uses 0, used by 0
- [Go package `stock`](@root/stock.md) · library · Package stock counts the products in the store room. · uses 0, used by 0
