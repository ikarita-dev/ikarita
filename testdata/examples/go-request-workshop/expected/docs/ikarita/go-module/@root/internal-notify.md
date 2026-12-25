---
type: Part
title: "Go package internal/notify"
description: "Package notify tells a member about a loan."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `internal/notify`

# Go package `internal/notify`

- Kind: Go package
- Output: library
- Code: [`internal/notify/notify.go`](../../../../internal/notify/notify.go)

## What it does

> Package notify tells a member about a loan.

## Entry points and pages

None.

## Uses

None.

## Used by

- [Go package `cmd/status`](cmd-status.md) · exact · Go import · [`cmd/status/main.go:8`](../../../../cmd/status/main.go#L8)
- [Go package `internal/stock`](internal-stock.md) · exact · Go import · [`internal/stock/stock.go:9`](../../../../internal/stock/stock.go#L9)

Indirect: 1 more part, through the parts above.

## Addresses to check

- `notify.go`: approximate: `/loans`, `/status/bell`

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_status[["Go package cmd/status · binary"]]
  go_module___Aroot__internal_notify[["Go package internal/notify · library"]]:::this
  go_module___Aroot__internal_stock[["Go package internal/stock · library"]]
  go_module___Aroot__cmd_status --> go_module___Aroot__internal_notify
  go_module___Aroot__internal_stock --> go_module___Aroot__internal_notify
  classDef this stroke-width:3px
```
