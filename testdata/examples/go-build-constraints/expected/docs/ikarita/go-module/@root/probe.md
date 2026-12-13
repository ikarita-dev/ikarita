---
type: Part
title: "Go package probe"
description: "Package probe reads a probe with C code."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/sensors`](../@root.md) › Go package `probe`

# Go package `probe`

- Kind: Go package
- Output: library
- Code: [`probe/probe.go`](../../../../probe/probe.go)

## What it does

> Package probe reads a probe with C code.

## Entry points and pages

None.

## Uses

- [Go package `internal/units`](internal-units.md) · exact · Go import · [`probe/probe.go:7`](../../../../probe/probe.go#L7)

## Used by

None at this level.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__internal_units[["Go package internal/units · library"]]
  go_module___Aroot__probe[["Go package probe · library"]]:::this
  go_module___Aroot__probe --> go_module___Aroot__internal_units
  classDef this stroke-width:3px
```
