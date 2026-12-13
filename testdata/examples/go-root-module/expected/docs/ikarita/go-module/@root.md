---
type: Part
title: "Go module example.com/inventory"
description: "Package inventory counts the items on each shelf of the store."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/inventory`

# Go module `example.com/inventory`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package inventory counts the items on each shelf of the store.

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
  subgraph go_module___Aroot ["Go module example.com/inventory"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__cmd_count[["Go package cmd/count · binary"]]
  end
  go_module___Aroot__cmd_count --> go_module___Aroot___Aroot
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `cmd/count`](@root/cmd-count.md) · binary · Command count prints the number of items that it gets as arguments. · uses 1, used by 0

### Row 2

- [Go package `.`](@root/@root.md) · library · Package inventory counts the items on each shelf of the store. · uses 0, used by 1
