---
type: Part
title: "Go package cmd/status"
description: "The status server says if the workshop is open."
x-ikarita-format: "1"
---

[Map](../../README.md) › [Go module `example.com/workshop`](../@root.md) › Go package `cmd/status`

# Go package `cmd/status`

- Kind: Go package
- Output: binary
- Code: [`cmd/status/main.go`](../../../../cmd/status/main.go)

## What it does

> The status server says if the workshop is open.

## Entry points and pages

- REST `GET /status/open` · [`cmd/status/main.go:27`](../../../../cmd/status/main.go#L27)
- REST `POST /status/bell` · [`cmd/status/main.go:27`](../../../../cmd/status/main.go#L27)

## Uses

- [Go package `internal/clock`](internal-clock.md) · exact · Go import · [`cmd/status/main.go:7`](../../../../cmd/status/main.go#L7)
- [Go package `internal/notify`](internal-notify.md) · exact · Go import · [`cmd/status/main.go:8`](../../../../cmd/status/main.go#L8)

## Used by

None.

## Neighbours

```mermaid
flowchart TB
  go_module___Aroot__cmd_status[["Go package cmd/status · binary"]]:::this
  go_module___Aroot__internal_clock[["Go package internal/clock · library"]]
  go_module___Aroot__internal_notify[["Go package internal/notify · library"]]
  go_module___Aroot__cmd_status --> go_module___Aroot__internal_clock
  go_module___Aroot__cmd_status --> go_module___Aroot__internal_notify
  classDef this stroke-width:3px
```
