---
type: Part
title: "Go module example.com/sensors"
description: "Package sensors reads the sensors of the house."
x-ikarita-format: "1"
---

[Map](../README.md) › Go module `example.com/sensors`

# Go module `example.com/sensors`

- Kind: Go module
- Code: [`go.mod`](../../../go.mod)

## What it does

> Package sensors reads the sensors of the house.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

None at this level.

## Neighbours

None at this level.

## Inside

This level has 5 parts inside, 0 related parts outside and 2 relations.

```mermaid
flowchart TB
  subgraph go_module___Aroot ["Go module example.com/sensors"]
    go_module___Aroot___Aroot[["Go package . · library"]]
    go_module___Aroot__clib[["Go package clib · library"]]
    go_module___Aroot__internal_mac[["Go package internal/mac · library"]]
    go_module___Aroot__internal_units[["Go package internal/units · library"]]
    go_module___Aroot__probe[["Go package probe · library"]]
  end
  go_module___Aroot___Aroot --> go_module___Aroot__internal_units
  go_module___Aroot__probe --> go_module___Aroot__internal_units
```

The rows are the rows of the interactive page. A part is above the parts that it uses, or in the same row, except in a cycle.

### Row 1

- [Go package `.`](@root/@root.md) · library · Package sensors reads the sensors of the house. · uses 1, used by 0
- [Go package `clib`](@root/clib.md) · library · Package clib wraps a C library. · uses 0, used by 0
- [Go package `internal/mac`](@root/internal-mac.md) · library · Package mac reads the sensors of a Mac. · uses 0, used by 0
- [Go package `probe`](@root/probe.md) · library · Package probe reads a probe with C code. · uses 1, used by 0

### Row 2

- [Go package `internal/units`](@root/internal-units.md) · library · Package units has the units of the sensors. · uses 0, used by 2
