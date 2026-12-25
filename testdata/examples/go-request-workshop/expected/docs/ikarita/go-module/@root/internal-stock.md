---
type: Part
title: "Go package internal/stock"
description: "Package stock says which tools a member can take."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/stock`

# Go package `internal/stock`

- Kind: Go package
- Output: library
- Code: [`internal/stock/stock.go`](../../../../internal/stock/stock.go)

## What it does

> Package stock says which tools a member can take.

## Entry points and pages

None.

## Uses

- [Go package `internal/clock`](internal-clock.md) · exact · Go import · [`internal/stock/stock.go:8`](../../../../internal/stock/stock.go#L8)
- [Go package `internal/notify`](internal-notify.md) · exact · Go import · [`internal/stock/stock.go:9`](../../../../internal/stock/stock.go#L9)

## Used by

- [Go package `cmd/desk`](cmd-desk.md) · exact · Go import · [`cmd/desk/main.go:13`](../../../../cmd/desk/main.go#L13)

## Addresses to check

- `stock.go`: `/loans`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_desk[["Go package cmd/desk · binary"]]
  go_module___Aroot__internal_clock[["Go package internal/clock · library"]]
  go_module___Aroot__internal_notify[["Go package internal/notify · library"]]
  go_module___Aroot__internal_stock[["Go package internal/stock · library"]]:::this
  go_module___Aroot__cmd_desk --> go_module___Aroot__internal_stock
  go_module___Aroot__internal_stock --> go_module___Aroot__internal_clock
  go_module___Aroot__internal_stock --> go_module___Aroot__internal_notify
  classDef this stroke-width:3px
```
