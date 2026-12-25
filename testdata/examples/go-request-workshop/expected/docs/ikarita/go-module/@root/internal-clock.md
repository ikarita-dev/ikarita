---
type: Part
title: "Go package internal/clock"
description: "Package clock gives the day in the time zone of the workshop."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/clock`

# Go package `internal/clock`

- Kind: Go package
- Output: library
- Code: [`internal/clock/clock.go`](../../../../internal/clock/clock.go)

## What it does

> Package clock gives the day in the time zone of the workshop.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/board`](cmd-board.md) · exact · Go import · [`cmd/board/main.go:10`](../../../../cmd/board/main.go#L10)
- [Go package `cmd/status`](cmd-status.md) · exact · Go import · [`cmd/status/main.go:7`](../../../../cmd/status/main.go#L7)
- [Go package `internal/stock`](internal-stock.md) · exact · Go import · [`internal/stock/stock.go:8`](../../../../internal/stock/stock.go#L8)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `clock.go`: `/board/today`, `/loans`, `/status/open`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_board[["Go package cmd/board · binary"]]
  go_module___Aroot__cmd_status[["Go package cmd/status · binary"]]
  go_module___Aroot__internal_clock[["Go package internal/clock · library"]]:::this
  go_module___Aroot__internal_stock[["Go package internal/stock · library"]]
  go_module___Aroot__cmd_board --> go_module___Aroot__internal_clock
  go_module___Aroot__cmd_status --> go_module___Aroot__internal_clock
  go_module___Aroot__internal_stock --> go_module___Aroot__internal_clock
  classDef this stroke-width:3px
```
