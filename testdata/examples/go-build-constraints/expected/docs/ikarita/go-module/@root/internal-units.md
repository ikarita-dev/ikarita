---
type: Part
title: "Go package internal/units"
description: "Package units has the units of the sensors."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/sensors`](../@root.md) › Go package `internal/units`

# Go package `internal/units`

- Kind: Go package
- Output: library
- Code: [`internal/units/units.go`](../../../../internal/units/units.go)

## What it does

> Package units has the units of the sensors.

## Entry points and pages

None.

## Uses

None at this level.

## Used by

- [Go package `.`](@root.md) · exact · Go import · [`sensors.go:4`](../../../../sensors.go#L4)
- [Go package `probe`](probe.md) · exact · Go import · [`probe/probe.go:7`](../../../../probe/probe.go#L7)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot___Aroot[["Go package . · library"]]
  go_module___Aroot__internal_units[["Go package internal/units · library"]]:::this
  go_module___Aroot__probe[["Go package probe · library"]]
  go_module___Aroot___Aroot --> go_module___Aroot__internal_units
  go_module___Aroot__probe --> go_module___Aroot__internal_units
  classDef this stroke-width:3px
```
