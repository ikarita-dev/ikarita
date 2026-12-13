---
type: Part
title: "Go module example.com/zoo"
description: "No description in the code."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/zoo`

# Go module `example.com/zoo`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

No description in the code.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 3 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/zoo"]
    go_module___Aroot__animals[["Go package animals · library"]]
    go_module___Aroot__food[["Go package food · library"]]
    go_module___Aroot__keepers[["Go package keepers · library"]]
  end
  go_module___Aroot__animals --> go_module___Aroot__food
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `animals`](@root/animals.md) · library · Package alpha names the animals of the zoo. · uses 1, used by 0
- [Go package `keepers`](@root/keepers.md) · library · Package keepers has the keepers of the zoo. · uses 0, used by 0

### Row 2

- [Go package `food`](@root/food.md) · library · Package food has the food of the animals. · uses 0, used by 1
