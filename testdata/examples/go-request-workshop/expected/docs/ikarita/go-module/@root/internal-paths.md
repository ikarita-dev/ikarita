---
type: Part
title: "Go package internal/paths"
description: "Package paths has the addresses that more than one page uses."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/paths`

# Go package `internal/paths`

- Kind: Go package
- Output: library
- Code: [`internal/paths/paths.go`](../../../../internal/paths/paths.go)

## What it does

> Package paths has the addresses that more than one page uses.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · Go import · [`cmd/desk/main.go:12`](../../../../cmd/desk/main.go#L12)

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__internal_paths[["Go package internal/paths · library"]]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__internal_paths
  classDef this stroke-width:3px
```
