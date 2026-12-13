---
type: Part
title: "Go module example.com/garden"
description: "Package garden plans the beds of a garden."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/garden`

# Go module `example.com/garden`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package garden plans the beds of a garden.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 2 parts inside, 0 related parts outside and 1 relation.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/garden"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__internal_soil[["Go package internal/soil · library"]]
  end
  go_module___Aroot___Aroot --> go_module___Aroot__internal_soil
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · library · Package garden plans the beds of a garden. · uses 1, used by 0

### Row 2

- [Go package `internal/soil`](@root/internal-soil.md) · library · Package soil knows the depth of the soil. · uses 0, used by 1
